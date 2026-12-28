import {
  listUsers,
  patchUser,
  type AdminUser,
} from "@/api/admin";
import PageHeader from "@/components/PageHeader";
import { formatDateTime, providerLabel } from "@/utils/format";
import {
  Button,
  Input,
  Select,
  Switch,
  Table,
  message,
} from "antd";
import type { ColumnsType } from "antd/es/table";
import { useCallback, useEffect, useRef, useState } from "react";
import { Link, useSearchParams } from "react-router-dom";

const PAGE_SIZE = 20;

export default function UsersPage() {
  const [searchParams, setSearchParams] = useSearchParams();
  const statusFilter =
    (searchParams.get("status") as AdminUser["status"] | null) ?? "";
  const roleFilter =
    (searchParams.get("role") as AdminUser["role"] | null) ?? "";
  const [items, setItems] = useState<AdminUser[]>([]);
  const [total, setTotal] = useState(0);
  const [page, setPage] = useState(1);
  const [search, setSearch] = useState("");
  const [loading, setLoading] = useState(false);
  const [updatingId, setUpdatingId] = useState<string | null>(null);
  const debounceRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const loadUsers = useCallback(async () => {
    setLoading(true);
    try {
      const result = await listUsers({
        q: search || undefined,
        page,
        page_size: PAGE_SIZE,
        status: (statusFilter || undefined) as AdminUser["status"] | undefined,
        role: (roleFilter || undefined) as AdminUser["role"] | undefined,
      });
      setItems(result.items);
      setTotal(result.total);
    } catch (err) {
      message.error(err instanceof Error ? err.message : "加载用户失败");
    } finally {
      setLoading(false);
    }
  }, [page, roleFilter, search, statusFilter]);

  useEffect(() => {
    void loadUsers();
  }, [loadUsers]);

  useEffect(() => {
    setPage(1);
  }, [roleFilter, statusFilter]);

  const updateFilter = (key: "status" | "role", value: string) => {
    const next = new URLSearchParams(searchParams);
    if (value) {
      next.set(key, value);
    } else {
      next.delete(key);
    }
    setSearchParams(next, { replace: true });
  };

  const clearFilters = () => {
    setSearchParams({}, { replace: true });
  };

  const handleSearchChange = (value: string) => {
    if (debounceRef.current) {
      clearTimeout(debounceRef.current);
    }
    debounceRef.current = setTimeout(() => {
      setPage(1);
      setSearch(value.trim());
    }, 300);
  };

  const updateUser = async (
    userId: string,
    input: Parameters<typeof patchUser>[1],
  ) => {
    setUpdatingId(userId);
    try {
      const updated = await patchUser(userId, input);
      setItems((prev) =>
        prev.map((item) => (item.id === userId ? updated : item)),
      );
      message.success("用户已更新");
    } catch (err) {
      message.error(err instanceof Error ? err.message : "更新失败");
    } finally {
      setUpdatingId(null);
    }
  };

  const columns: ColumnsType<AdminUser> = [
    {
      title: "用户",
      key: "user",
      width: 260,
      render: (_: unknown, record) => (
        <div className="cell-main">
          <Link className="cell-title" to={`/users/${record.id}`}>
            {record.email}
          </Link>
          <span className="cell-sub">
            {record.name || "未填写姓名"} · ID {record.id.slice(0, 8)}
          </span>
        </div>
      ),
    },
    {
      title: "登录来源",
      dataIndex: "provider",
      key: "provider",
      width: 110,
      render: (provider: string) => providerLabel(provider),
    },
    {
      title: "状态",
      dataIndex: "status",
      key: "status",
      width: 100,
      render: (status: AdminUser["status"], record) => (
        <Switch
          checked={status === "active"}
          checkedChildren="启用"
          unCheckedChildren="停用"
          loading={updatingId === record.id}
          onChange={(checked) =>
            void updateUser(record.id, {
              status: checked ? "active" : "disabled",
            })
          }
        />
      ),
    },
    {
      title: "角色",
      dataIndex: "role",
      key: "role",
      width: 120,
      render: (role: AdminUser["role"], record) => (
        <Select<AdminUser["role"]>
          value={role}
          style={{ width: 100 }}
          disabled={updatingId === record.id}
          options={[
            { value: "user", label: "用户" },
            { value: "admin", label: "管理员" },
          ]}
          onChange={(nextRole) =>
            void updateUser(record.id, { role: nextRole })
          }
        />
      ),
    },
    {
      title: "注册时间",
      dataIndex: "created_at",
      key: "created_at",
      width: 160,
      render: (value: string) => formatDateTime(value),
    },
    {
      title: "最近登录",
      dataIndex: "last_login_at",
      key: "last_login_at",
      width: 160,
      render: (value: string | null) => formatDateTime(value, "从未登录"),
    },
    {
      title: "最近同步",
      dataIndex: "last_sync_at",
      key: "last_sync_at",
      width: 160,
      render: (value: string | null) => formatDateTime(value, "从未同步"),
    },
    {
      title: "操作",
      key: "actions",
      width: 72,
      render: (_, record) => (
        <Link to={`/users/${record.id}`}>
          <Button type="link" size="small">查看</Button>
        </Link>
      ),
    },
  ];

  return (
    <div>
      <PageHeader
        title="用户"
        description="查找账号、调整角色，或停用异常账号。"
      />

      <div className="page-toolbar">
        <div className="page-toolbar__filters">
          <Input.Search
            aria-label="搜索用户"
            placeholder="搜索邮箱、姓名或 ID"
            allowClear
            onChange={(e) => handleSearchChange(e.target.value)}
            onSearch={(value) => {
              if (debounceRef.current) {
                clearTimeout(debounceRef.current);
              }
              setPage(1);
              setSearch(value.trim());
            }}
            style={{ width: 280 }}
          />
          <Select
            aria-label="按账号状态筛选"
            allowClear
            placeholder="全部状态"
            style={{ width: 120 }}
            value={statusFilter || undefined}
            options={[
              { value: "active", label: "已启用" },
              { value: "disabled", label: "已停用" },
            ]}
            onChange={(value) => updateFilter("status", value ?? "")}
          />
          <Select
            aria-label="按账号角色筛选"
            allowClear
            placeholder="全部角色"
            style={{ width: 120 }}
            value={roleFilter || undefined}
            options={[
              { value: "user", label: "用户" },
              { value: "admin", label: "管理员" },
            ]}
            onChange={(value) => updateFilter("role", value ?? "")}
          />
          {statusFilter || roleFilter ? (
            <Button type="text" size="small" onClick={clearFilters}>
              清除筛选
            </Button>
          ) : null}
        </div>
        <span className="page-toolbar__meta">
          {statusFilter || roleFilter
            ? `筛选到 ${total} 位用户`
            : `共 ${total} 位用户`}
        </span>
      </div>

      <Table
        rowKey="id"
        columns={columns}
        dataSource={items}
        loading={loading}
        pagination={{
          current: page,
          pageSize: PAGE_SIZE,
          total,
          showSizeChanger: false,
          showTotal: (count) => `共 ${count} 位用户`,
          onChange: (nextPage) => setPage(nextPage),
        }}
        locale={{ emptyText: "没有匹配的用户。可以清空搜索或筛选条件。" }}
        scroll={{ x: 980 }}
      />
    </div>
  );
}
