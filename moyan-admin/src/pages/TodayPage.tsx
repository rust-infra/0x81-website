import {
  getLlmSettings,
  getPodcastConfig,
  getRehearseSettings,
  getSttSettings,
  getTtsSettings,
  listCollectJobs,
  listDecks,
  listUsers,
  type CollectJobListResult,
  type LlmSettings,
  type PodcastConfig,
  type RehearseSettings,
  type SttSettings,
  type TtsSettings,
} from "@/api/admin";
import PageHeader from "@/components/PageHeader";
import { formatDateTime } from "@/utils/format";
import {
  collectServiceIssues,
  type ServiceSnapshot,
} from "@/utils/serviceStatus";
import {
  ArrowRightOutlined,
  CheckCircleOutlined,
  PlusOutlined,
  ReloadOutlined,
  UploadOutlined,
} from "@ant-design/icons";
import { Alert, Button, Skeleton, Space, Tag } from "antd";
import { useCallback, useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";

type JobStatusKey =
  | "failed"
  | "paused"
  | "ready"
  | "queued"
  | "fetching_captions"
  | "extracting";

type JobPages = Partial<Record<JobStatusKey, CollectJobListResult>>;

type PendingItem = {
  id: string;
  tone: "error" | "warning" | "info";
  label: string;
  title: string;
  detail: string;
  actionLabel: string;
  to: string;
};

const EMPTY_SERVICES: ServiceSnapshot = {};

export default function TodayPage() {
  const navigate = useNavigate();
  const [jobPages, setJobPages] = useState<JobPages>({});
  const [counts, setCounts] = useState({
    activeUsers: 0,
    disabledUsers: 0,
    decks: 0,
  });
  const [services, setServices] = useState<ServiceSnapshot>(EMPTY_SERVICES);
  const [servicesReady, setServicesReady] = useState(false);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [refreshKey, setRefreshKey] = useState(0);

  const reload = useCallback(() => setRefreshKey((key) => key + 1), []);

  useEffect(() => {
    let cancelled = false;

    const loadOperations = async () => {
      setLoading(true);
      setError(null);
      try {
        const [
          failed,
          paused,
          ready,
          queued,
          fetching,
          extracting,
          activeUsers,
          disabledUsers,
          decks,
        ] = await Promise.all([
          listCollectJobs({ status: "failed", page: 1, page_size: 4 }),
          listCollectJobs({ status: "paused", page: 1, page_size: 4 }),
          listCollectJobs({ status: "ready", page: 1, page_size: 4 }),
          listCollectJobs({ status: "queued", page: 1, page_size: 1 }),
          listCollectJobs({
            status: "fetching_captions",
            page: 1,
            page_size: 1,
          }),
          listCollectJobs({ status: "extracting", page: 1, page_size: 1 }),
          listUsers({ status: "active", page: 1, page_size: 1 }),
          listUsers({ status: "disabled", page: 1, page_size: 1 }),
          listDecks({ page: 1, page_size: 1 }),
        ]);
        if (cancelled) return;
        setJobPages({
          failed,
          paused,
          ready,
          queued,
          fetching_captions: fetching,
          extracting,
        });
        setCounts({
          activeUsers: activeUsers.total,
          disabledUsers: disabledUsers.total,
          decks: decks.total,
        });
      } catch (err) {
        if (cancelled) return;
        setError(err instanceof Error ? err.message : "加载待处理数据失败");
      } finally {
        if (!cancelled) setLoading(false);
      }
    };

    const loadServices = async () => {
      const results = await Promise.allSettled([
        getLlmSettings(),
        getSttSettings(),
        getTtsSettings(),
        getPodcastConfig(),
        getRehearseSettings(),
      ]);
      if (cancelled) return;
      const value = <T,>(index: number): T | null => {
        const result = results[index];
        return result.status === "fulfilled" ? (result.value as T) : null;
      };
      setServices({
        llm: value<LlmSettings>(0),
        stt: value<SttSettings>(1),
        tts: value<TtsSettings>(2),
        podcast: value<PodcastConfig>(3),
        rehearse: value<RehearseSettings>(4),
      });
      setServicesReady(true);
    };

    void loadOperations();
    void loadServices();
    return () => {
      cancelled = true;
    };
  }, [refreshKey]);

  const pending: PendingItem[] = [];
  const failed = jobPages.failed;
  const paused = jobPages.paused;
  const ready = jobPages.ready;

  if (failed && failed.total > 0) {
    const latest = failed.items[0];
    pending.push({
      id: "failed-jobs",
      tone: "error",
      label: "采集失败",
      title: `${failed.total} 个视频任务失败`,
      detail: latest
        ? `${latest.title || latest.url}${
            latest.error ? ` · ${latest.error}` : " · 查看失败原因后重试"
          }`
        : "查看失败原因后重试或删除。",
      actionLabel: "处理失败任务",
      to: "/collect?status=failed",
    });
  }

  if (servicesReady) {
    for (const issue of collectServiceIssues(services)) {
      pending.push({
        id: `service-${issue.id}`,
        tone: issue.tone,
        label: "配置未生效",
        title: issue.title,
        detail: issue.detail,
        actionLabel: issue.actionLabel,
        to: `/settings?tab=${issue.tab}`,
      });
    }
  }

  if (paused && paused.total > 0) {
    const latest = paused.items[0];
    pending.push({
      id: "paused-jobs",
      tone: "warning",
      label: "任务中停",
      title: `${paused.total} 个采集任务停在半途`,
      detail: latest
        ? `${latest.title || latest.url} · ${formatDateTime(latest.updated_at)} 更新`
        : "检查后继续或复制为新任务。",
      actionLabel: "查看暂停任务",
      to: "/collect?status=paused",
    });
  }

  if (ready && ready.total > 0) {
    const latest = ready.items[0];
    pending.push({
      id: "ready-jobs",
      tone: "info",
      label: "候选可检查",
      title: `${ready.total} 个任务已有候选卡片`,
      detail: latest
        ? `${latest.title || latest.url} · ${latest.draft_card_count} 张候选`
        : "检查卡片后导入需要维护的词库。",
      actionLabel: "检查候选卡片",
      to: "/collect?status=ready",
    });
  }

  const running =
    (jobPages.queued?.total ?? 0) +
    (jobPages.fetching_captions?.total ?? 0) +
    (jobPages.extracting?.total ?? 0);

  return (
    <div>
      <PageHeader
        title="待处理"
        description="先处理失败任务、未生效配置和停在半途的采集，再检查已完成可导入的候选。"
        actions={
          <Space wrap>
            <Button
              icon={<ReloadOutlined />}
              loading={loading}
              onClick={reload}
            >
              刷新
            </Button>
            <Button
              icon={<UploadOutlined />}
              onClick={() => navigate("/import")}
            >
              导入 Excel
            </Button>
            <Button
              type="primary"
              icon={<PlusOutlined />}
              onClick={() => navigate("/collect?create=1")}
            >
              新建视频采集
            </Button>
          </Space>
        }
      />

      {error ? (
        <Alert
          type="error"
          showIcon
          message="待处理数据加载失败"
          description={error}
          action={
            <Button size="small" onClick={reload}>
              重试
            </Button>
          }
          style={{ marginBottom: 20 }}
        />
      ) : null}

      {loading && !error ? (
        <div className="surface-panel">
          <Skeleton active paragraph={{ rows: 6 }} />
        </div>
      ) : null}

      {!loading && !error ? (
        <>
          <section className="context-strip" aria-label="当前运行概况">
            <div className="context-cell">
              <span className="context-cell__label">正在采集</span>
              <strong>{running} 个任务</strong>
              <small>
                排队 {jobPages.queued?.total ?? 0} · 拉字幕{" "}
                {jobPages.fetching_captions?.total ?? 0} · LLM 整理{" "}
                {jobPages.extracting?.total ?? 0}
              </small>
            </div>
            <div className="context-cell">
              <span className="context-cell__label">候选待检查</span>
              <strong>{ready?.total ?? 0} 个任务</strong>
              <small>完成后先检查再导入词库</small>
            </div>
            <div className="context-cell">
              <span className="context-cell__label">系统词库</span>
              <strong>{counts.decks} 个</strong>
              <small>所有学习端共用</small>
            </div>
            <div className="context-cell">
              <span className="context-cell__label">账号</span>
              <strong>{counts.activeUsers} 个正常</strong>
              <small>{counts.disabledUsers} 个已停用</small>
            </div>
          </section>

          <section className="surface-panel" aria-labelledby="pending-title">
            <div className="section-head">
              <div>
                <h2 id="pending-title">现在要处理</h2>
                <p>按影响排序；每项都给出下一步。</p>
              </div>
              <Tag color={pending.length > 0 ? "warning" : "success"}>
                {pending.length > 0 ? `${pending.length} 项待处理` : "没有待办"}
              </Tag>
            </div>

            {pending.length > 0 ? (
              <div className="action-list">
                {pending.map((item, index) => (
                  <article className="action-row" key={item.id}>
                    <Tag
                      color={
                        item.tone === "error"
                          ? "error"
                          : item.tone === "warning"
                            ? "warning"
                            : "processing"
                      }
                      className="action-row__tag"
                    >
                      {item.label}
                    </Tag>
                    <div className="action-row__body">
                      <h3>{item.title}</h3>
                      <p>{item.detail}</p>
                    </div>
                    <Button
                      type={index === 0 ? "primary" : "default"}
                      onClick={() => navigate(item.to)}
                    >
                      {item.actionLabel}
                    </Button>
                  </article>
                ))}
              </div>
            ) : (
              <div className="empty-state">
                <CheckCircleOutlined />
                <h3>现在没有卡住的任务</h3>
                <p>可以新建一次视频采集，或直接检查现有系统词库。</p>
                <Space wrap>
                  <Button
                    type="primary"
                    onClick={() => navigate("/collect?create=1")}
                  >
                    新建视频采集
                  </Button>
                  <Button onClick={() => navigate("/decks")}>
                    查看系统词库 <ArrowRightOutlined />
                  </Button>
                </Space>
              </div>
            )}
          </section>
        </>
      ) : null}
    </div>
  );
}
