#!/usr/bin/env python3
"""墨言 / 职演 Postgres 库的每日备份（在 Docker 容器内执行 pg_dump）。

备份对象是 `moyan-postgres` 容器里的 `moyan`（或容器 POSTGRES_DB）和 `rehearse`
两个库，使用 PostgreSQL custom format（.dump）。每个文件落盘后立即用
`pg_restore --list` 校验；本地默认保留 7 天。

备份和数据库同盘时，整盘故障会一起丢；需要异盘/异地冗余请把
`/data/storage-backup` 再同步到外部存储。

配置（优先级：命令行 > 环境变量 > /etc/moyan-db-backup.conf > 默认值）
  MOYAN_BACKUP_LOCAL_DIR              默认 /data/storage-backup
  MOYAN_BACKUP_LOCAL_KEEP_DAYS        默认 7；0 = 不清理
  MOYAN_BACKUP_CONTAINER              默认按 compose service label 自动找 moyan-postgres
  MOYAN_BACKUP_DATABASES              默认自动发现主库 + rehearse，逗号分隔

用法
  backup-moyan-db.py
  backup-moyan-db.py --local-keep-days 3
"""

from __future__ import annotations

import argparse
import hashlib
import os
import re
import shutil
import subprocess
import sys
import time
from datetime import datetime, timezone

DEFAULT_LOCAL_DIR = "/data/storage-backup"
DEFAULT_LOCAL_KEEP_DAYS = 7
DEFAULT_CONTAINER_SERVICE = "moyan-postgres"
CONFIG_FILE = "/etc/moyan-db-backup.conf"
DUMP_NAME_RE = re.compile(r"^[A-Za-z0-9_.-]+-\d{8}-\d{6}\.dump$")
DATABASE_NAME_RE = re.compile(r"^[A-Za-z0-9_][A-Za-z0-9_$-]{0,62}$")


def read_config(path: str = CONFIG_FILE) -> dict[str, str]:
    """读 systemd 用的同一份配置，保证手工命令行跑与定时任务一致。"""
    config: dict[str, str] = {}
    try:
        with open(path, "r", encoding="utf-8") as handle:
            for line in handle:
                line = line.strip()
                if not line or line.startswith("#") or "=" not in line:
                    continue
                key, _, value = line.partition("=")
                value = value.strip().strip('"').strip("'")
                config[key.strip()] = value
    except OSError:
        pass
    return config


def log(message: str) -> None:
    print(
        f"[{datetime.now(timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ')}] {message}",
        file=sys.stderr,
        flush=True,
    )


def run_checked(args: list[str], *, stdin=None) -> subprocess.CompletedProcess:
    try:
        return subprocess.run(
            args,
            stdin=stdin,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            check=True,
        )
    except FileNotFoundError as error:
        raise SystemExit(f"找不到命令：{args[0]}（{error}）") from error
    except subprocess.CalledProcessError as error:
        stderr = error.stderr.decode("utf-8", "replace").strip()
        raise SystemExit(
            f"命令失败（exit {error.returncode}）：{' '.join(args[:4])}\n{stderr}"
        ) from error


def discover_container(configured: str) -> str:
    if configured:
        return configured
    result = run_checked(
        [
            "docker",
            "ps",
            "--filter",
            f"label=com.docker.compose.service={DEFAULT_CONTAINER_SERVICE}",
            "--format",
            "{{.ID}}",
        ]
    )
    ids = [line.strip() for line in result.stdout.decode().splitlines() if line.strip()]
    if len(ids) != 1:
        raise SystemExit(
            f"找到 {len(ids)} 个 {DEFAULT_CONTAINER_SERVICE} 容器（期望 1 个）；"
            "请检查 compose 状态，或用 MOYAN_BACKUP_CONTAINER / --container 显式指定"
        )
    return ids[0]


def container_env(container: str, name: str, default: str) -> str:
    result = run_checked(
        ["docker", "exec", container, "sh", "-c", f'printf %s "${{{name}:-}}"']
    )
    value = result.stdout.decode().strip()
    return value or default


def resolve_databases(container: str, configured: str) -> list[str]:
    if configured:
        databases = [item.strip() for item in configured.split(",") if item.strip()]
    else:
        primary = container_env(container, "POSTGRES_DB", "moyan")
        databases = [primary]
        if "rehearse" not in databases:
            databases.append("rehearse")
    if not databases:
        raise SystemExit("没有要备份的数据库")
    for database in databases:
        if not DATABASE_NAME_RE.fullmatch(database):
            raise SystemExit(f"非法数据库名：{database!r}")
    return databases


def sha256_file(path: str) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def dump_database(container: str, database: str, stamp: str, directory: str) -> str:
    final_path = os.path.join(directory, f"{database}-{stamp}.dump")
    temp_path = os.path.join(directory, f".{database}-{stamp}.dump.tmp")
    if os.path.exists(final_path):
        raise SystemExit(f"备份文件已存在：{final_path}")

    log(f"备份 {database} -> {final_path}")
    fd = os.open(temp_path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    try:
        with os.fdopen(fd, "wb") as output:
            command = [
                "docker",
                "exec",
                container,
                "sh",
                "-eu",
                "-c",
                'PGPASSWORD="${POSTGRES_PASSWORD:-}" exec pg_dump '
                '-U "${POSTGRES_USER:-moyan}" -Fc -Z 6 -d "$1"',
                "moyan-db-backup",
                database,
            ]
            process = subprocess.Popen(command, stdout=output, stderr=subprocess.PIPE)
            _, stderr = process.communicate()
            if process.returncode != 0:
                detail = stderr.decode("utf-8", "replace").strip()
                raise SystemExit(
                    f"pg_dump {database} 失败（exit {process.returncode}）：{detail}"
                )
            output.flush()
            os.fsync(output.fileno())

        size = os.path.getsize(temp_path)
        if size == 0:
            raise SystemExit(f"pg_dump {database} 生成了空文件")

        with open(temp_path, "rb") as verify_input:
            verify = subprocess.run(
                ["docker", "exec", "-i", container, "pg_restore", "--list"],
                stdin=verify_input,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.PIPE,
            )
        if verify.returncode != 0:
            detail = verify.stderr.decode("utf-8", "replace").strip()
            raise SystemExit(f"pg_restore --list 校验 {database} 失败：{detail}")

        os.replace(temp_path, final_path)
    except Exception:
        try:
            os.unlink(temp_path)
        except FileNotFoundError:
            pass
        raise

    digest = sha256_file(final_path)
    log(f"完成 {database}：{size} 字节，sha256={digest[:16]}")
    return final_path


def prune_local(
    directory: str, keep_days: int, protect: set[str] | None = None
) -> tuple[int, int]:
    protect = protect or set()
    removed = 0
    freed = 0
    now = time.time()
    for entry in os.listdir(directory):
        path = os.path.join(directory, entry)
        if not os.path.isfile(path) or entry in protect:
            continue
        if DUMP_NAME_RE.fullmatch(entry):
            if keep_days > 0 and os.path.getmtime(path) < now - keep_days * 86400:
                size = os.path.getsize(path)
                os.remove(path)
                removed += 1
                freed += size
        elif entry.startswith(".") and entry.endswith(".dump.tmp"):
            if os.path.getmtime(path) < now - 86400:
                size = os.path.getsize(path)
                os.remove(path)
                removed += 1
                freed += size
    return removed, freed


def main() -> int:
    config = read_config()

    def configured(env_name: str, fallback: str = "") -> str:
        return os.environ.get(env_name) or config.get(env_name) or fallback

    parser = argparse.ArgumentParser(description="Postgres 库备份（Docker pg_dump）")
    parser.add_argument("--local-dir", default=configured("MOYAN_BACKUP_LOCAL_DIR", DEFAULT_LOCAL_DIR))
    parser.add_argument(
        "--local-keep-days",
        type=int,
        default=int(
            configured("MOYAN_BACKUP_LOCAL_KEEP_DAYS", str(DEFAULT_LOCAL_KEEP_DAYS))
        ),
    )
    parser.add_argument(
        "--container", default=configured("MOYAN_BACKUP_CONTAINER", "")
    )
    parser.add_argument("--databases", default=configured("MOYAN_BACKUP_DATABASES", ""))
    args = parser.parse_args()

    if args.local_keep_days < 0:
        raise SystemExit("--local-keep-days 不能为负数")
    if shutil.which("docker") is None:
        raise SystemExit("找不到 docker 命令")

    os.makedirs(args.local_dir, mode=0o700, exist_ok=True)
    usage = shutil.disk_usage(args.local_dir)
    if usage.free < 128 * 1024 * 1024:
        log(
            f"警告：{args.local_dir} 所在磁盘仅剩 {usage.free / 1024 / 1024:.1f} MiB"
        )

    container = discover_container(args.container)
    databases = resolve_databases(container, args.databases)
    stamp = datetime.now(timezone.utc).strftime("%Y%m%d-%H%M%S")

    removed, freed = prune_local(args.local_dir, args.local_keep_days)
    if removed:
        log(f"备份前清理旧文件 {removed} 个，释放 {freed} 字节")

    created = []
    for database in databases:
        created.append(dump_database(container, database, stamp, args.local_dir))

    removed, freed = prune_local(
        args.local_dir,
        args.local_keep_days,
        protect={os.path.basename(path) for path in created},
    )
    if removed:
        log(f"备份后清理旧文件 {removed} 个，释放 {freed} 字节")
    log(
        f"完成：{len(created)} 个库（{', '.join(databases)}），"
        f"保留策略 {args.local_keep_days} 天，目录 {args.local_dir}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
