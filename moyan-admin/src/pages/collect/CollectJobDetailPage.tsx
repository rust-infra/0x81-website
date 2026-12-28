import {
  collectYoutubeImport,
  copyCollectJob,
  deleteCollectJob,
  downloadCollectJobAudio,
  downloadCollectJobCaptions,
  getCollectJob,
  listDecks,
  pauseCollectJob,
  type CollectJob,
  type Deck,
} from "@/api/admin";
import PageHeader from "@/components/PageHeader";
import {
  POLL_MS,
  draftRowsFromJob,
  formatDuration,
  isRunningStatus,
  llmProgressFromJob,
  pipelineWithLlmProgress,
  statusColor,
  statusLabel,
  type PreviewRow,
} from "@/pages/collect/collectShared";
import {
  ArrowLeftOutlined,
  CopyOutlined,
  DeleteOutlined,
  DownloadOutlined,
  FileTextOutlined,
  MoreOutlined,
  PauseCircleOutlined,
} from "@ant-design/icons";
import {
  Alert,
  Button,
  Checkbox,
  Dropdown,
  Input,
  Modal,
  Progress,
  Radio,
  Select,
  Skeleton,
  Space,
  Steps,
  Table,
  Tag,
  Typography,
  message,
} from "antd";
import type { ColumnsType } from "antd/es/table";
import { useCallback, useEffect, useMemo, useState } from "react";
import { useNavigate, useParams } from "react-router-dom";

const JOB_STATUS_HINT: Record<string, string> = {
  queued: "任务已提交，等待开始拉取字幕。",
  fetching_captions: "正在拉取字幕，完成后进入 LLM 整理。",
  extracting: "正在用 LLM 整理候选卡片，完成后可检查并导入。",
  ready: "任务已完成，请检查候选卡片后导入词库。",
  failed: "任务失败；查看原因后复制为新任务重试。",
  paused: "任务已暂停；可复制为新任务重新开始。",
};

export default function CollectJobDetailPage() {
  const { jobId } = useParams<{ jobId: string }>();
  const navigate = useNavigate();
  const [job, setJob] = useState<CollectJob | null>(null);
  const [loading, setLoading] = useState(true);
  const [rows, setRows] = useState<PreviewRow[]>([]);
  const [previewPage, setPreviewPage] = useState(1);
  const [previewPageSize, setPreviewPageSize] = useState(50);
  const [decks, setDecks] = useState<Deck[]>([]);
  const [targetMode, setTargetMode] = useState<"create" | "merge">("create");
  const [deckName, setDeckName] = useState("");
  const [mergeDeckId, setMergeDeckId] = useState<string>();
  const [importing, setImporting] = useState(false);
  const [downloading, setDownloading] = useState<"audio" | "captions" | null>(
    null,
  );
  const [nowMs, setNowMs] = useState(() => Date.now());

  useEffect(() => {
    void listDecks({ page: 1, page_size: 100 })
      .then((pageResult) => setDecks(pageResult.items))
      .catch(() => undefined);
  }, []);

  const loadJob = useCallback(async () => {
    if (!jobId) {
      return;
    }
    try {
      const next = await getCollectJob(jobId);
      setJob(next);
      if (next.status === "ready") {
        setDeckName((prev) => prev || next.title || "");
        // Keep in-progress edits across poll refreshes.
        setRows((prev) => (prev.length > 0 ? prev : draftRowsFromJob(next)));
      } else {
        setRows([]);
      }
    } catch (err) {
      message.error(err instanceof Error ? err.message : "任务详情加载失败");
      setJob(null);
    } finally {
      setLoading(false);
    }
  }, [jobId]);

  useEffect(() => {
    setLoading(true);
    void loadJob();
    const timer = window.setInterval(() => {
      void loadJob();
    }, POLL_MS);
    return () => window.clearInterval(timer);
  }, [loadJob]);

  useEffect(() => {
    if (job?.status !== "extracting") {
      return;
    }
    const timer = window.setInterval(() => setNowMs(Date.now()), 1000);
    return () => window.clearInterval(timer);
  }, [job?.status]);

  const handlePause = async () => {
    if (!jobId) return;
    try {
      await pauseCollectJob(jobId);
      message.success("已请求暂停");
      await loadJob();
    } catch (err) {
      message.error(err instanceof Error ? err.message : "暂停失败");
    }
  };

  const handleDownloadCaptions = async () => {
    if (!jobId) return;
    setDownloading("captions");
    try {
      await downloadCollectJobCaptions(jobId);
      message.success("字幕已下载");
    } catch (err) {
      message.error(err instanceof Error ? err.message : "字幕下载失败");
    } finally {
      setDownloading(null);
    }
  };

  const handleDownloadAudio = async () => {
    if (!jobId) return;
    setDownloading("audio");
    try {
      await downloadCollectJobAudio(jobId);
      message.success("音频已下载");
    } catch (err) {
      message.error(err instanceof Error ? err.message : "音频下载失败");
    } finally {
      setDownloading(null);
    }
  };

  const handleCopy = async () => {
    if (!jobId) return;
    try {
      const created = await copyCollectJob(jobId);
      message.success("已复制为新任务");
      navigate(`/collect/${created.id}`);
    } catch (err) {
      message.error(err instanceof Error ? err.message : "复制失败");
    }
  };

  const handleDelete = async () => {
    if (!jobId) return;
    try {
      await deleteCollectJob(jobId);
      message.success("已删除");
      navigate("/collect");
    } catch (err) {
      message.error(err instanceof Error ? err.message : "删除失败");
    }
  };

  const confirmDelete = () => {
    if (!job) return;
    Modal.confirm({
      title: "删除这个采集任务？",
      content: job.title
        ? `「${job.title}」的候选卡片和任务进度都会被删除。`
        : "候选卡片和任务进度都会被删除。",
      okText: "删除任务",
      okButtonProps: { danger: true },
      cancelText: "取消",
      onOk: handleDelete,
    });
  };

  const handleImport = async () => {
    const selected = rows.filter((r) => r.selected);
    if (selected.length === 0) {
      message.error("请至少勾选一张卡片");
      return;
    }
    if (targetMode === "create" && !deckName.trim()) {
      message.error("请填写新建词库名称");
      return;
    }
    if (targetMode === "merge" && !mergeDeckId) {
      message.error("请选择目标词库");
      return;
    }

    setImporting(true);
    try {
      const result = await collectYoutubeImport({
        target:
          targetMode === "create"
            ? {
                mode: "create",
                name: deckName.trim(),
                description: job?.source_url
                  ? `From YouTube ${job.source_url}`
                  : undefined,
                source_key: job?.video_id
                  ? `yt_${job.video_id}_${Date.now()}`
                  : undefined,
              }
            : { mode: "merge", deck_id: mergeDeckId! },
        cards: selected.map(({ selected: _s, key: _k, ...card }) => card),
      });
      message.success(
        `导入完成：新建 ${result.created_cards}，跳过 ${result.skipped_cards}`,
      );
      navigate(`/decks/${result.deck_id}/cards`);
    } catch (err) {
      message.error(err instanceof Error ? err.message : "导入失败");
    } finally {
      setImporting(false);
    }
  };

  const previewColumns: ColumnsType<PreviewRow> = useMemo(
    () => [
      {
        title: "选",
        dataIndex: "selected",
        width: 48,
        render: (_: boolean, record) => (
          <Checkbox
            checked={record.selected}
            aria-label={`选择卡片 ${record.front || record.key}`}
            onChange={(e) => {
              const checked = e.target.checked;
              setRows((prev) =>
                prev.map((row) =>
                  row.key === record.key ? { ...row, selected: checked } : row,
                ),
              );
            }}
          />
        ),
      },
      {
        title: "正面",
        dataIndex: "front",
        render: (value: string, record) => (
          <Input
            value={value}
            onChange={(e) => {
              const front = e.target.value;
              setRows((prev) =>
                prev.map((row) =>
                  row.key === record.key ? { ...row, front } : row,
                ),
              );
            }}
          />
        ),
      },
      {
        title: "背面",
        dataIndex: "back",
        render: (value: string, record) => (
          <Input
            value={value}
            onChange={(e) => {
              const back = e.target.value;
              setRows((prev) =>
                prev.map((row) =>
                  row.key === record.key ? { ...row, back } : row,
                ),
              );
            }}
          />
        ),
      },
      {
        title: "发音",
        dataIndex: "pronunciation",
        width: 160,
        render: (value: string | null | undefined, record) => (
          <Input
            value={value ?? ""}
            onChange={(e) => {
              const pronunciation = e.target.value || null;
              setRows((prev) =>
                prev.map((row) =>
                  row.key === record.key ? { ...row, pronunciation } : row,
                ),
              );
            }}
          />
        ),
      },
      {
        title: "例句",
        key: "examples",
        ellipsis: true,
        render: (_: unknown, record) =>
          record.examples?.length
            ? record.examples
                .map((ex) => ex.sentence_en)
                .filter(Boolean)
                .join(" / ")
            : "—",
      },
    ],
    [],
  );

  const selectedCount = rows.filter((row) => row.selected).length;
  const toggleAllRows = (checked: boolean) => {
    setRows((prev) => prev.map((row) => ({ ...row, selected: checked })));
  };

  if (!jobId) {
    return null;
  }

  if (!loading && !job) {
    return (
      <div>
        <PageHeader
          title="采集任务"
          description="检查候选卡片并导入词库。"
          actions={
            <Button
              icon={<ArrowLeftOutlined />}
              onClick={() => navigate("/collect")}
            >
              返回任务列表
            </Button>
          }
        />
        <Alert
          type="warning"
          showIcon
          message="任务不存在或已删除"
          description="请返回任务列表重新选择。"
        />
      </div>
    );
  }

  const llmProgress = job ? llmProgressFromJob(job, nowMs) : null;
  const pipeline = job
    ? pipelineWithLlmProgress(job.status, llmProgress)
    : null;

  return (
    <div>
      <PageHeader
        title={job?.title || "采集任务"}
        description={
          job
            ? JOB_STATUS_HINT[job.status] ?? "查看任务状态和候选卡片。"
            : "查看任务状态和候选卡片。"
        }
        meta={
          job ? (
            <>
              <Tag color={statusColor(job.status)}>
                {statusLabel(job.status)}
              </Tag>
              {job.video_id ? <Tag>{job.video_id}</Tag> : null}
            </>
          ) : null
        }
        actions={
          job ? (
            <Space wrap>
              <Button
                icon={<FileTextOutlined />}
                loading={downloading === "captions"}
                disabled={!job.caption_text || downloading !== null}
                onClick={() => void handleDownloadCaptions()}
              >
                下载字幕
              </Button>
              <Button
                icon={<DownloadOutlined />}
                loading={downloading === "audio"}
                disabled={!job.video_id || downloading !== null}
                onClick={() => void handleDownloadAudio()}
              >
                下载音频
              </Button>
              <Button
                icon={<ArrowLeftOutlined />}
                onClick={() => navigate("/collect")}
              >
                返回任务列表
              </Button>
              {isRunningStatus(job.status) ? (
                <Button
                  icon={<PauseCircleOutlined />}
                  onClick={() => void handlePause()}
                >
                  暂停任务
                </Button>
              ) : null}
              <Dropdown
                trigger={["click"]}
                menu={{
                  items: [
                    {
                      key: "copy",
                      icon: <CopyOutlined />,
                      label: "复制为新任务",
                      onClick: () => void handleCopy(),
                    },
                    { type: "divider" },
                    {
                      key: "delete",
                      icon: <DeleteOutlined />,
                      label: "删除任务",
                      danger: true,
                      onClick: confirmDelete,
                    },
                  ],
                }}
              >
                <Button icon={<MoreOutlined />}>更多</Button>
              </Dropdown>
            </Space>
          ) : null
        }
      />

      {loading && !job ? (
        <div className="surface-panel">
          <Skeleton active paragraph={{ rows: 5 }} />
        </div>
      ) : null}

      {job ? (
        <>
          <section className="surface-panel">
            <div className="section-head">
              <div>
                <h2>任务来源</h2>
                <p>
                  <Typography.Link
                    href={job.source_url || job.url}
                    target="_blank"
                    rel="noreferrer"
                  >
                    {job.title || job.url}
                  </Typography.Link>
                </p>
              </div>
              <Typography.Text
                type="secondary"
                copyable={{ text: job.id }}
                className="job-id"
              >
                {job.id}
              </Typography.Text>
            </div>

            {pipeline ? (
              <Steps
                size="small"
                current={pipeline.current}
                items={pipeline.items}
              />
            ) : null}

            {llmProgress ? (
              <div className="progress-summary">
                <div className="progress-summary__row">
                  <strong>
                    LLM 整理{" "}
                    {llmProgress.chunkTotal > 0
                      ? `${llmProgress.chunkDone}/${llmProgress.chunkTotal} 段`
                      : llmProgress.active
                        ? "准备中"
                        : "已完成"}
                  </strong>
                  <span>
                    已提取 {llmProgress.cardCount} 个词汇
                    {llmProgress.elapsedMs != null
                      ? ` · 已耗时 ${formatDuration(llmProgress.elapsedMs)}`
                      : ""}
                    {llmProgress.active && llmProgress.etaMs != null
                      ? ` · 预计剩余 ${formatDuration(llmProgress.etaMs)}`
                      : ""}
                  </span>
                </div>
                <Progress
                  percent={llmProgress.percent}
                  showInfo={false}
                  status={
                    job.status === "failed"
                      ? "exception"
                      : llmProgress.active
                        ? "active"
                        : "success"
                  }
                />
              </div>
            ) : null}

            {job.error ? (
              <Alert
                type="error"
                showIcon
                message="采集失败"
                description={job.error}
                style={{ marginTop: 16 }}
              />
            ) : null}

            {isRunningStatus(job.status) ? (
              <Typography.Text
                type="secondary"
                className="progress-refresh-note"
              >
                页面每 2 秒自动刷新进度。
              </Typography.Text>
            ) : null}
          </section>

          {rows.length > 0 ? (
            <section className="surface-panel">
              <div className="section-head">
                <div>
                  <h2>候选卡片</h2>
                  <p>
                    已选 {selectedCount} / {rows.length} 张；可直接修改内容后再导入。
                  </p>
                </div>
                <Space wrap>
                  <Button size="small" onClick={() => toggleAllRows(true)}>
                    全选
                  </Button>
                  <Button size="small" onClick={() => toggleAllRows(false)}>
                    清空选择
                  </Button>
                </Space>
              </div>

              <div className="import-action-bar">
                <div className="import-target">
                  <span className="form-block__label">导入到</span>
                  <Radio.Group
                    value={targetMode}
                    onChange={(e) => setTargetMode(e.target.value)}
                  >
                    <Radio value="create">新建词库</Radio>
                    <Radio value="merge">合并到已有词库</Radio>
                  </Radio.Group>
                  {targetMode === "create" ? (
                    <Input
                      value={deckName}
                      onChange={(e) => setDeckName(e.target.value)}
                      placeholder="词库名称"
                    />
                  ) : (
                    <Select
                      placeholder="选择目标词库"
                      value={mergeDeckId}
                      onChange={setMergeDeckId}
                      options={decks.map((deck) => ({
                        value: deck.id,
                        label: deck.name,
                      }))}
                      style={{ minWidth: 220 }}
                    />
                  )}
                </div>
                <Button
                  type="primary"
                  loading={importing}
                  disabled={selectedCount === 0}
                  onClick={() => void handleImport()}
                >
                  导入已选 {selectedCount} 张
                </Button>
              </div>

              <Table
                rowKey="key"
                columns={previewColumns}
                dataSource={rows}
                pagination={{
                  current: previewPage,
                  pageSize: previewPageSize,
                  showSizeChanger: true,
                  showTotal: (count) => `共 ${count} 张候选`,
                  onChange: (nextPage, nextSize) => {
                    setPreviewPage(nextPage);
                    setPreviewPageSize(nextSize);
                  },
                }}
                size="small"
                scroll={{ x: 900 }}
              />
            </section>
          ) : null}

          {job.status === "ready" && rows.length === 0 ? (
            <section className="surface-panel">
              <div className="empty-state">
                <h3>任务完成了，但没有候选卡片</h3>
                <p>可以复制为新任务，补充字幕后重新整理。</p>
                <Button
                  icon={<CopyOutlined />}
                  onClick={() => void handleCopy()}
                >
                  复制为新任务
                </Button>
              </div>
            </section>
          ) : null}
        </>
      ) : null}
    </div>
  );
}
