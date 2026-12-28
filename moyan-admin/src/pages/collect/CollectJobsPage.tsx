import {
  copyCollectJob,
  createCollectJob,
  deleteCollectJob,
  listCollectJobs,
  pauseCollectJob,
  type CollectJobListItem,
} from "@/api/admin";
import PageHeader from "@/components/PageHeader";
import {
  DEFAULT_PROXY,
  POLL_MS,
  PROXY_ENABLED_KEY,
  PROXY_STORAGE_KEY,
  isRunningStatus,
  loadProxyEnabled,
  loadProxyUrl,
  statusColor,
  statusLabel,
} from "@/pages/collect/collectShared";
import {
  CopyOutlined,
  DeleteOutlined,
  MoreOutlined,
  PauseCircleOutlined,
  PlusOutlined,
  ReloadOutlined,
} from "@ant-design/icons";
import { formatDateTime } from "@/utils/format";
import {
  Button,
  Dropdown,
  Drawer,
  Form,
  Input,
  Modal,
  Select,
  Space,
  Switch,
  Table,
  Tag,
  message,
} from "antd";
import type { ColumnsType } from "antd/es/table";
import { useCallback, useEffect, useState } from "react";
import { useNavigate, useSearchParams } from "react-router-dom";

export default function CollectJobsPage() {
  const navigate = useNavigate();
  const [searchParams, setSearchParams] = useSearchParams();
  const [jobs, setJobs] = useState<CollectJobListItem[]>([]);
  const [total, setTotal] = useState(0);
  const [page, setPage] = useState(1);
  const [pageSize] = useState(20);
  const [q, setQ] = useState("");
  const [qInput, setQInput] = useState("");
  const statusFilter = searchParams.get("status") || undefined;
  const [listLoading, setListLoading] = useState(false);
  const [createOpen, setCreateOpen] = useState(
    () => searchParams.get("create") === "1",
  );
  const [url, setUrl] = useState(
    "https://www.youtube.com/watch?v=LqG1q5NpOBE",
  );
  const [proxyEnabled, setProxyEnabled] = useState(loadProxyEnabled);
  const [proxyUrl, setProxyUrl] = useState(loadProxyUrl);
  const [submitting, setSubmitting] = useState(false);

  useEffect(() => {
    if (searchParams.get("create") === "1") {
      setCreateOpen(true);
    }
  }, [searchParams]);

  const updateStatusFilter = (value?: string) => {
    const next = new URLSearchParams(searchParams);
    if (value) {
      next.set("status", value);
    } else {
      next.delete("status");
    }
    setSearchParams(next, { replace: true });
    setPage(1);
  };

  const closeCreateDrawer = () => {
    setCreateOpen(false);
    if (searchParams.has("create")) {
      const next = new URLSearchParams(searchParams);
      next.delete("create");
      setSearchParams(next, { replace: true });
    }
  };

  const refreshJobs = useCallback(async () => {
    setListLoading(true);
    try {
      const result = await listCollectJobs({
        q: q || undefined,
        status: statusFilter,
        page,
        page_size: pageSize,
      });
      setJobs(result.items);
      setTotal(result.total);
    } catch (err) {
      message.error(err instanceof Error ? err.message : "任务列表加载失败");
    } finally {
      setListLoading(false);
    }
  }, [q, statusFilter, page, pageSize]);

  useEffect(() => {
    sessionStorage.setItem(PROXY_ENABLED_KEY, proxyEnabled ? "1" : "0");
  }, [proxyEnabled]);

  useEffect(() => {
    sessionStorage.setItem(PROXY_STORAGE_KEY, proxyUrl);
  }, [proxyUrl]);

  useEffect(() => {
    void refreshJobs();
    const timer = window.setInterval(() => {
      void refreshJobs();
    }, POLL_MS);
    return () => window.clearInterval(timer);
  }, [refreshJobs]);

  const handleCreate = async () => {
    if (!url.trim()) {
      message.error("请输入 YouTube 链接");
      return;
    }
    if (proxyEnabled && !proxyUrl.trim()) {
      message.error("已启用代理，请填写代理地址");
      return;
    }
    setSubmitting(true);
    try {
      const job = await createCollectJob({
        url: url.trim(),
        proxy: proxyEnabled ? proxyUrl.trim() : undefined,
      });
      message.success("已创建采集任务");
      setCreateOpen(false);
      setPage(1);
      await refreshJobs();
      navigate(`/collect/${job.id}`);
    } catch (err) {
      message.error(err instanceof Error ? err.message : "创建任务失败");
    } finally {
      setSubmitting(false);
    }
  };

  const handlePause = async (id: string) => {
    try {
      await pauseCollectJob(id);
      message.success("已请求暂停");
      await refreshJobs();
    } catch (err) {
      message.error(err instanceof Error ? err.message : "暂停失败");
    }
  };

  const handleDelete = async (id: string) => {
    try {
      await deleteCollectJob(id);
      message.success("已删除");
      await refreshJobs();
    } catch (err) {
      message.error(err instanceof Error ? err.message : "删除失败");
    }
  };

  const handleCopy = async (id: string) => {
    try {
      const job = await copyCollectJob(id);
      message.success("已复制为新任务");
      setPage(1);
      await refreshJobs();
      navigate(`/collect/${job.id}`);
    } catch (err) {
      message.error(err instanceof Error ? err.message : "复制失败");
    }
  };

  const confirmDelete = (record: CollectJobListItem) => {
    Modal.confirm({
      title: "删除这个采集任务？",
      content: record.title
        ? `「${record.title}」的候选卡片和任务进度都会被删除。`
        : "候选卡片和任务进度都会被删除。",
      okText: "删除任务",
      okButtonProps: { danger: true },
      cancelText: "取消",
      onOk: () => handleDelete(record.id),
    });
  };

  const columns: ColumnsType<CollectJobListItem> = [
    {
      title: "状态",
      dataIndex: "status",
      width: 110,
      render: (status: string) => (
        <Tag color={statusColor(status)}>{statusLabel(status)}</Tag>
      ),
    },
    {
      title: "任务",
      key: "title",
      ellipsis: true,
      render: (_: unknown, record) => (
        <div className="cell-main">
          <span className="cell-title">{record.title || "未命名视频"}</span>
          <span className="cell-sub">{record.url}</span>
        </div>
      ),
    },
    {
      title: "候选卡片",
      dataIndex: "draft_card_count",
      width: 100,
      render: (count: number) => (count > 0 ? `${count} 张` : "—"),
    },
    {
      title: "更新时间",
      dataIndex: "updated_at",
      width: 170,
      render: (v: string) => formatDateTime(v),
    },
    {
      title: "操作",
      key: "actions",
      width: 150,
      render: (_: unknown, record) => (
        <Space size={4}>
          <Button
            size="small"
            type="link"
            onClick={() => navigate(`/collect/${record.id}`)}
          >
            查看
          </Button>
          <Dropdown
            trigger={["click"]}
            menu={{
              items: [
                {
                  key: "pause",
                  icon: <PauseCircleOutlined />,
                  label: isRunningStatus(record.status)
                    ? "暂停任务"
                    : "任务未在运行",
                  disabled: !isRunningStatus(record.status),
                  onClick: () => void handlePause(record.id),
                },
                {
                  key: "copy",
                  icon: <CopyOutlined />,
                  label: "复制为新任务",
                  onClick: () => void handleCopy(record.id),
                },
                { type: "divider" },
                {
                  key: "delete",
                  icon: <DeleteOutlined />,
                  label: "删除任务",
                  danger: true,
                  onClick: () => confirmDelete(record),
                },
              ],
            }}
          >
            <Button size="small" icon={<MoreOutlined />}>
              更多
            </Button>
          </Dropdown>
        </Space>
      ),
    },
  ];

  return (
    <div>
      <PageHeader
        title="视频转词库"
        description="把 YouTube 视频转成候选卡片，检查后导入系统词库。"
        actions={
          <Space wrap>
            <Button
              icon={<ReloadOutlined />}
              loading={listLoading}
              onClick={() => void refreshJobs()}
            >
              刷新
            </Button>
            <Button
              type="primary"
              icon={<PlusOutlined />}
              onClick={() => setCreateOpen(true)}
            >
              新建采集任务
            </Button>
          </Space>
        }
      />

      <div className="page-toolbar">
        <div className="page-toolbar__filters">
          <Input.Search
            aria-label="搜索采集任务"
            allowClear
            placeholder="搜索标题、链接或视频 ID"
            style={{ width: 320 }}
            value={qInput}
            onChange={(e) => setQInput(e.target.value)}
            onSearch={(value) => {
              setPage(1);
              setQ(value.trim());
            }}
          />
          <Select
            aria-label="按采集状态筛选"
            allowClear
            placeholder="全部状态"
            style={{ width: 150 }}
            value={statusFilter}
            onChange={updateStatusFilter}
            options={[
              { value: "queued", label: "排队中" },
              { value: "fetching_captions", label: "拉取字幕" },
              { value: "extracting", label: "LLM 整理" },
              { value: "ready", label: "已完成" },
              { value: "failed", label: "失败" },
              { value: "paused", label: "已暂停" },
            ]}
          />
          {statusFilter ? (
            <Button
              type="text"
              size="small"
              onClick={() => updateStatusFilter(undefined)}
            >
              清除筛选
            </Button>
          ) : null}
        </div>
        <span className="page-toolbar__meta">
          {statusFilter ? `筛选到 ${total} 个任务` : `共 ${total} 个任务`}
        </span>
      </div>

      <Table
        rowKey="id"
        size="middle"
        loading={listLoading}
        columns={columns}
        dataSource={jobs}
        pagination={{
          current: page,
          pageSize,
          total,
          onChange: (next) => setPage(next),
          showTotal: (t) => `共 ${t} 个任务`,
        }}
        locale={{
          emptyText: statusFilter
            ? "这个状态下没有任务，可以清除筛选查看全部。"
            : "还没有采集任务。点击右上角「新建采集任务」，粘贴 YouTube 链接开始。",
        }}
        scroll={{ x: 920 }}
      />

      <Drawer
        title="新建采集任务"
        open={createOpen}
        onClose={closeCreateDrawer}
        width={480}
        destroyOnHidden
        extra={
          <Button
            type="primary"
            loading={submitting}
            onClick={() => void handleCreate()}
          >
            创建任务
          </Button>
        }
      >
        <Form layout="vertical">
          <Form.Item
            label="YouTube 链接"
            required
            extra="支持 youtube.com/watch、youtu.be 和 Shorts 链接。"
          >
            <Input
              value={url}
              onChange={(e) => setUrl(e.target.value)}
              placeholder="https://www.youtube.com/watch?v=..."
              disabled={submitting}
            />
          </Form.Item>
          <Form.Item
            label="使用代理"
            extra="访问 YouTube 或模型不通时再开启；一般可保持关闭。"
          >
            <Space align="center" wrap>
              <Switch
                checked={proxyEnabled}
                onChange={setProxyEnabled}
                disabled={submitting}
                checkedChildren="开"
                unCheckedChildren="关"
              />
              <Input
                style={{ width: 280 }}
                value={proxyUrl}
                onChange={(e) => setProxyUrl(e.target.value)}
                placeholder={DEFAULT_PROXY}
                disabled={submitting || !proxyEnabled}
              />
            </Space>
          </Form.Item>
        </Form>
      </Drawer>
    </div>
  );
}
