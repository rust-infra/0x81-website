import {
  deleteConfig,
  listConfigs,
  upsertConfig,
  type ConfigEntry,
  type JsonValue,
} from "@/api/admin";
import PageHeader from "@/components/PageHeader";
import {
  DeleteOutlined,
  EditOutlined,
  PlusOutlined,
  ReloadOutlined,
} from "@ant-design/icons";
import {
  Button,
  Form,
  Input,
  Modal,
  Popconfirm,
  Space,
  Table,
  Tag,
  Typography,
  message,
} from "antd";
import type { ColumnsType } from "antd/es/table";
import dayjs from "dayjs";
import { useCallback, useEffect, useMemo, useState } from "react";

interface ConfigFormValues {
  key: string;
  value: string;
}

function parseJsonValue(raw: string): JsonValue {
  const text = raw.trim();
  if (!text) {
    throw new Error("请输入 JSON 值（默认 {}）");
  }
  try {
    return JSON.parse(text) as JsonValue;
  } catch (err) {
    const detail = err instanceof Error ? err.message : String(err);
    throw new Error(`JSON 格式错误：${detail}`);
  }
}

function validateJsonText(
  _rule: unknown,
  value?: string,
): Promise<void> {
  try {
    parseJsonValue(value ?? "");
    return Promise.resolve();
  } catch (err) {
    return Promise.reject(
      err instanceof Error ? err : new Error("JSON 格式错误"),
    );
  }
}

function valuePreview(value: JsonValue): string {
  const text = JSON.stringify(value) ?? "null";
  return text.length > 120 ? `${text.slice(0, 120)}…` : text;
}

export default function ConfigsPage() {
  const [form] = Form.useForm<ConfigFormValues>();
  const [items, setItems] = useState<ConfigEntry[]>([]);
  const [loading, setLoading] = useState(false);
  const [search, setSearch] = useState("");
  const [modalOpen, setModalOpen] = useState(false);
  const [editing, setEditing] = useState<ConfigEntry | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const loadConfigs = useCallback(async () => {
    setLoading(true);
    try {
      const result = await listConfigs();
      setItems(result.items);
    } catch (err) {
      message.error(err instanceof Error ? err.message : "加载配置失败");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadConfigs();
  }, [loadConfigs]);

  const filteredItems = useMemo(() => {
    const keyword = search.trim().toLowerCase();
    if (!keyword) {
      return items;
    }
    return items.filter((item) => item.key.toLowerCase().includes(keyword));
  }, [items, search]);

  const openCreateModal = () => {
    setEditing(null);
    form.resetFields();
    form.setFieldsValue({ key: "", value: "{}" });
    setModalOpen(true);
  };

  const openEditModal = (item: ConfigEntry) => {
    setEditing(item);
    form.resetFields();
    form.setFieldsValue({
      key: item.key,
      value: JSON.stringify(item.value, null, 2),
    });
    setModalOpen(true);
  };

  const handleFormatJson = () => {
    try {
      const raw = form.getFieldValue("value") as string | undefined;
      const value = parseJsonValue(raw ?? "");
      form.setFieldValue("value", JSON.stringify(value, null, 2));
      void form.validateFields(["value"]).catch(() => undefined);
    } catch (err) {
      message.error(err instanceof Error ? err.message : "JSON 格式错误");
    }
  };

  const handleSubmit = async () => {
    try {
      const values = await form.validateFields();
      const key = (editing?.key ?? values.key).trim();
      const value = parseJsonValue(values.value);

      setSubmitting(true);
      const saved = await upsertConfig(key, value);
      message.success(editing ? "配置已更新" : "配置已创建");

      setItems((prev) => {
        const next = prev.filter((item) => item.key !== saved.key);
        next.push(saved);
        next.sort((a, b) => a.key.localeCompare(b.key));
        return next;
      });
      setModalOpen(false);
      setEditing(null);
    } catch (err) {
      if (err instanceof Error && err.message) {
        message.error(err.message);
      }
    } finally {
      setSubmitting(false);
    }
  };

  const handleDelete = async (key: string) => {
    try {
      await deleteConfig(key);
      setItems((prev) => prev.filter((item) => item.key !== key));
      message.success("配置已删除");
    } catch (err) {
      message.error(err instanceof Error ? err.message : "删除配置失败");
    }
  };

  const columns: ColumnsType<ConfigEntry> = [
    {
      title: "Key",
      dataIndex: "key",
      key: "key",
      width: 260,
      render: (key: string) => (
        <Typography.Text code copyable>
          {key}
        </Typography.Text>
      ),
    },
    {
      title: "Value（JSON）",
      dataIndex: "value",
      key: "value",
      render: (value: JsonValue) => (
        <Space size={8} align="start">
          <Tag
            style={{
              marginInlineEnd: 0,
              color: "var(--admin-accent-strong)",
              background: "var(--admin-accent-soft)",
              borderColor: "var(--admin-line)",
            }}
          >
            JSON
          </Tag>
          <Typography.Text
            code
            style={{ whiteSpace: "normal", wordBreak: "break-all" }}
          >
            {valuePreview(value)}
          </Typography.Text>
        </Space>
      ),
    },
    {
      title: "更新时间",
      dataIndex: "updated_at",
      key: "updated_at",
      width: 180,
      render: (value: string) =>
        dayjs(value).format("YYYY-MM-DD HH:mm:ss"),
    },
    {
      title: "操作",
      key: "actions",
      width: 200,
      render: (_, record) => (
        <Space size="small">
          <Button
            type="link"
            size="small"
            icon={<EditOutlined />}
            onClick={() => openEditModal(record)}
          >
            查看/编辑
          </Button>
          <Popconfirm
            title="确认删除该配置？"
            description={`Key：${record.key}`}
            onConfirm={() => void handleDelete(record.key)}
          >
            <Button type="link" size="small" danger icon={<DeleteOutlined />}>
              删除
            </Button>
          </Popconfirm>
        </Space>
      ),
    },
  ];

  return (
    <div>
      <PageHeader
        title="运行配置"
        description="管理运行时开关和参数；保存后立即影响线上行为。"
        actions={
          <Button
            type="primary"
            icon={<PlusOutlined />}
            onClick={openCreateModal}
          >
            新增配置
          </Button>
        }
      />

      <div className="page-toolbar">
        <div className="page-toolbar__filters">
          <Input.Search
            aria-label="搜索配置 Key"
            placeholder="搜索配置 Key"
            allowClear
            value={search}
            onChange={(event) => setSearch(event.target.value)}
            style={{ width: 280 }}
          />
          <Button
            icon={<ReloadOutlined />}
            loading={loading}
            onClick={() => void loadConfigs()}
          >
            刷新
          </Button>
        </div>
        <span className="page-toolbar__meta">
          {search.trim()
            ? `匹配到 ${filteredItems.length} 项配置`
            : `共 ${filteredItems.length} 项配置`}
        </span>
      </div>

      <Table
        rowKey="key"
        columns={columns}
        dataSource={filteredItems}
        loading={loading}
        pagination={{
          pageSize: 20,
          showSizeChanger: true,
          showTotal: (count) => `共 ${count} 项配置`,
        }}
        locale={{
          emptyText: search.trim()
            ? "没有匹配的配置 Key。"
            : "还没有运行配置。点击右上角「新增配置」开始。",
        }}
        scroll={{ x: 900 }}
      />

      <Modal
        open={modalOpen}
        forceRender
        title={editing ? "编辑配置" : "新增配置"}
        width={720}
        okText="保存"
        cancelText="取消"
        confirmLoading={submitting}
        onOk={() => void handleSubmit()}
        onCancel={() => {
          if (!submitting) {
            setModalOpen(false);
            setEditing(null);
          }
        }}
      >
        <Form form={form} layout="vertical" requiredMark={false}>
          <Form.Item
            name="key"
            label="配置 Key"
            rules={[
              {
                required: true,
                whitespace: true,
                message: "请输入配置 Key",
              },
              {
                pattern: /^[A-Za-z0-9_.:-]+$/,
                message: "仅支持字母、数字和 . _ - :",
              },
              {
                max: 128,
                message: "Key 最长 128 个字符",
              },
            ]}
            extra={
              editing
                ? "Key 创建后不可修改。"
                : "支持字母、数字和 . _ - :，最长 128 个字符。"
            }
          >
            <Input
              placeholder="例如 feature.rollout"
              disabled={!!editing}
              autoComplete="off"
            />
          </Form.Item>
          <Form.Item
            name="value"
            label={
              <Space size="small">
                <span>配置值（JSON）</span>
                <Button
                  type="link"
                  size="small"
                  style={{ padding: 0, height: "auto" }}
                  onClick={handleFormatJson}
                >
                  格式化 JSON
                </Button>
              </Space>
            }
            rules={[{ validator: validateJsonText }]}
            extra="支持对象、数组及任意合法 JSON 值，默认 {}，最大 64 KB；保存前请确认影响范围。"
          >
            <Input.TextArea
              rows={14}
              spellCheck={false}
              style={{
                fontFamily:
                  "ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace",
                fontSize: 13,
              }}
            />
          </Form.Item>
        </Form>
      </Modal>
    </div>
  );
}
