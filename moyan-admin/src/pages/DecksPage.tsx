import {
  createDeck,
  deleteDeck,
  listDecks,
  updateDeck,
  type Deck,
} from "@/api/admin";
import PageHeader from "@/components/PageHeader";
import {
  DeleteOutlined,
  EditOutlined,
  MoreOutlined,
  PlusOutlined,
  UnorderedListOutlined,
} from "@ant-design/icons";
import {
  Button,
  ColorPicker,
  Dropdown,
  Form,
  Input,
  InputNumber,
  Modal,
  Space,
  Switch,
  Table,
  Tag,
  Typography,
  message,
} from "antd";
import type { ColumnsType } from "antd/es/table";
import { useCallback, useEffect, useRef, useState } from "react";
import { useNavigate } from "react-router-dom";

interface DeckFormValues {
  name: string;
  description?: string;
  color?: string;
  source_key?: string;
  is_active: boolean;
  sort_order?: number;
}

const PAGE_SIZE = 20;

export default function DecksPage() {
  const navigate = useNavigate();
  const [form] = Form.useForm<DeckFormValues>();
  const [items, setItems] = useState<Deck[]>([]);
  const [total, setTotal] = useState(0);
  const [page, setPage] = useState(1);
  const [search, setSearch] = useState("");
  const [loading, setLoading] = useState(false);
  const [modalOpen, setModalOpen] = useState(false);
  const [editingDeck, setEditingDeck] = useState<Deck | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const debounceRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const loadDecks = useCallback(async (q: string, currentPage: number) => {
    setLoading(true);
    try {
      const result = await listDecks({
        q: q || undefined,
        page: currentPage,
        page_size: PAGE_SIZE,
      });
      setItems(result.items);
      setTotal(result.total);
    } catch (err) {
      message.error(err instanceof Error ? err.message : "加载词库失败");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadDecks(search, page);
  }, [loadDecks, search, page]);

  const handleSearchChange = (value: string) => {
    if (debounceRef.current) {
      clearTimeout(debounceRef.current);
    }
    debounceRef.current = setTimeout(() => {
      setPage(1);
      setSearch(value.trim());
    }, 300);
  };

  const openCreateModal = () => {
    setEditingDeck(null);
    form.setFieldsValue({
      name: "",
      description: "",
      color: "#9a3d36",
      source_key: "",
      is_active: true,
      sort_order: 0,
    });
    setModalOpen(true);
  };

  const openEditModal = (deck: Deck) => {
    setEditingDeck(deck);
    form.setFieldsValue({
      name: deck.name,
      description: deck.description,
      color: deck.color ?? "#9a3d36",
      source_key: deck.source_key ?? "",
      is_active: deck.is_active,
      sort_order: deck.sort_order,
    });
    setModalOpen(true);
  };

  const handleSubmit = async () => {
    try {
      const values = await form.validateFields();
      setSubmitting(true);

      const payload = {
        name: values.name,
        description: values.description || undefined,
        color: values.color || undefined,
        source_key: values.source_key || undefined,
        is_active: values.is_active,
        sort_order: values.sort_order,
      };

      if (editingDeck) {
        await updateDeck(editingDeck.id, payload);
        message.success("词库已更新");
      } else {
        await createDeck(payload);
        message.success("词库已创建");
      }

      setModalOpen(false);
      void loadDecks(search, page);
    } catch (err) {
      if (err instanceof Error && err.message) {
        message.error(err.message);
      }
    } finally {
      setSubmitting(false);
    }
  };

  const handleDelete = (deck: Deck) => {
    Modal.confirm({
      title: "删除这个词库？",
      content: `「${deck.name}」下的 ${deck.card_count} 张卡片也会一起删除，无法恢复。`,
      okText: "删除词库",
      okButtonProps: { danger: true },
      cancelText: "取消",
      onOk: async () => {
        try {
          await deleteDeck(deck.id);
          message.success("词库已删除");
          void loadDecks(search, page);
        } catch (err) {
          message.error(err instanceof Error ? err.message : "删除失败");
          throw err;
        }
      },
    });
  };

  const columns: ColumnsType<Deck> = [
    {
      title: "词库",
      key: "name",
      render: (_: unknown, record) => (
        <div className="cell-main">
          <span className="cell-title">
            {record.color ? (
              <span
                className="cell-swatch"
                style={{ background: record.color }}
              />
            ) : null}
            {record.name}
          </span>
          <span className="cell-sub">
            {record.description || "未填写说明"}
          </span>
        </div>
      ),
    },
    {
      title: "卡片数",
      dataIndex: "card_count",
      key: "card_count",
      width: 96,
      render: (count: number) => `${count} 张`,
    },
    {
      title: "状态",
      dataIndex: "is_active",
      key: "is_active",
      width: 96,
      render: (active: boolean) =>
        active ? <Tag color="success">已启用</Tag> : <Tag>已停用</Tag>,
    },
    {
      title: "来源标识",
      dataIndex: "source_key",
      key: "source_key",
      width: 180,
      render: (value: string | null) =>
        value ? (
          <Typography.Text code>{value}</Typography.Text>
        ) : (
          <Typography.Text type="secondary">手动维护</Typography.Text>
        ),
    },
    {
      title: "排序",
      dataIndex: "sort_order",
      key: "sort_order",
      width: 72,
    },
    {
      title: "操作",
      key: "actions",
      width: 210,
      render: (_, record) => (
        <Space size={2}>
          <Button
            type="link"
            size="small"
            icon={<UnorderedListOutlined />}
            onClick={() => navigate(`/decks/${record.id}/cards`)}
          >
            管理卡片
          </Button>
          <Button
            type="link"
            size="small"
            icon={<EditOutlined />}
            onClick={() => openEditModal(record)}
          >
            编辑
          </Button>
          <Dropdown
            trigger={["click"]}
            menu={{
              items: [
                {
                  key: "delete",
                  danger: true,
                  icon: <DeleteOutlined />,
                  label: "删除词库",
                  onClick: () => handleDelete(record),
                },
              ],
            }}
          >
            <Button
              type="text"
              size="small"
              icon={<MoreOutlined />}
              aria-label={`更多操作：${record.name}`}
            />
          </Dropdown>
        </Space>
      ),
    },
  ];

  return (
    <div>
      <PageHeader
        title="系统词库"
        description="维护所有用户共用的词库；卡片和启用状态会直接影响学习端。"
        actions={
          <Button
            type="primary"
            icon={<PlusOutlined />}
            onClick={openCreateModal}
          >
            新建词库
          </Button>
        }
      />

      <div className="page-toolbar">
        <Input.Search
          aria-label="搜索系统词库"
          placeholder="搜索词库名称、说明或来源标识"
          allowClear
          onChange={(e) => handleSearchChange(e.target.value)}
          onSearch={(value) => {
            if (debounceRef.current) {
              clearTimeout(debounceRef.current);
            }
            setPage(1);
            setSearch(value.trim());
          }}
          style={{ width: 340 }}
        />
        <span className="page-toolbar__meta">共 {total} 个词库</span>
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
          showTotal: (count) => `共 ${count} 个词库`,
          onChange: (nextPage) => setPage(nextPage),
        }}
        locale={{ emptyText: "还没有词库。点击右上角「新建词库」开始。" }}
        scroll={{ x: 940 }}
      />

      <Modal
        title={editingDeck ? "编辑词库" : "新建词库"}
        open={modalOpen}
        onCancel={() => setModalOpen(false)}
        onOk={() => void handleSubmit()}
        confirmLoading={submitting}
        okText={editingDeck ? "保存修改" : "创建词库"}
        cancelText="取消"
        destroyOnHidden
      >
        <Form form={form} layout="vertical" style={{ marginTop: 16 }}>
          <Form.Item
            name="name"
            label="词库名称"
            rules={[{ required: true, message: "请输入名称" }]}
          >
            <Input />
          </Form.Item>
          <Form.Item name="description" label="说明（可选）">
            <Input.TextArea rows={3} />
          </Form.Item>
          <Form.Item name="color" label="主题色">
            <ColorPicker
              showText
              onChange={(_, hex) => form.setFieldValue("color", hex)}
            />
          </Form.Item>
          <Form.Item
            name="source_key"
            label="来源标识"
            extra="预置词库的固定标识，普通用户不可见；手动创建可留空。"
          >
            <Input placeholder="可选" />
          </Form.Item>
          <Form.Item name="sort_order" label="排序（越小越靠前）">
            <InputNumber style={{ width: "100%" }} />
          </Form.Item>
          <Form.Item
            name="is_active"
            label="对用户可见"
            valuePropName="checked"
          >
            <Switch checkedChildren="显示" unCheckedChildren="隐藏" />
          </Form.Item>
        </Form>
      </Modal>
    </div>
  );
}
