import { getUser, type AdminUserDetail } from "@/api/admin";
import PageHeader from "@/components/PageHeader";
import { formatDateTimeSeconds, providerLabel } from "@/utils/format";
import { ArrowLeftOutlined } from "@ant-design/icons";
import {
  Alert,
  Button,
  Descriptions,
  Skeleton,
  Table,
  Tag,
  Typography,
  message,
} from "antd";
import type { ColumnsType } from "antd/es/table";
import { useCallback, useEffect, useState } from "react";
import { Link, useNavigate, useParams } from "react-router-dom";

export default function UserDetailPage() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const [detail, setDetail] = useState<AdminUserDetail | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const loadDetail = useCallback(async () => {
    if (!id) {
      return;
    }

    setLoading(true);
    setError(null);
    try {
      const result = await getUser(id);
      setDetail(result);
    } catch (err) {
      const text = err instanceof Error ? err.message : "加载用户详情失败";
      setError(text);
      message.error(text);
    } finally {
      setLoading(false);
    }
  }, [id]);

  useEffect(() => {
    void loadDetail();
  }, [loadDetail]);

  const deckColumns: ColumnsType<AdminUserDetail["deck_summaries"][number]> = [
    {
      title: "词库",
      dataIndex: "name",
      key: "name",
      render: (name: string, record) => (
        <Link to={`/decks/${record.id}/cards`}>{name}</Link>
      ),
    },
    {
      title: "卡片数",
      dataIndex: "card_count",
      key: "card_count",
      width: 100,
      render: (count: number) => `${count} 张`,
    },
    {
      title: "来源",
      dataIndex: "is_system",
      key: "is_system",
      width: 100,
      render: (isSystem: boolean) =>
        isSystem ? <Tag color="blue">系统</Tag> : <Tag>个人</Tag>,
    },
  ];

  const user = detail?.user;
  const syncSummary = detail?.sync_summary;

  return (
    <div>
      <PageHeader
        title={user?.email ?? "用户详情"}
        description="查看账号身份、词库归属和同步情况。"
        meta={
          user ? (
            <>
              <Tag color={user.status === "active" ? "success" : "error"}>
                {user.status === "active" ? "已启用" : "已停用"}
              </Tag>
              <Tag color={user.role === "admin" ? "purple" : "default"}>
                {user.role === "admin" ? "管理员" : "普通用户"}
              </Tag>
            </>
          ) : null
        }
        actions={
          <Button
            icon={<ArrowLeftOutlined />}
            onClick={() => navigate("/users")}
          >
            返回用户列表
          </Button>
        }
      />

      {error ? (
        <Alert
          type="error"
          showIcon
          message="用户详情加载失败"
          description={error}
          style={{ marginBottom: 16 }}
        />
      ) : null}

      {loading && !detail ? (
        <div className="surface-panel">
          <Skeleton active paragraph={{ rows: 6 }} />
        </div>
      ) : null}

      {detail && user ? (
        <>
          <div className="detail-grid">
            <section className="surface-panel">
              <div className="section-head">
                <div>
                  <h2>账号信息</h2>
                  <p>用于确认身份、登录来源和当前状态。</p>
                </div>
              </div>
              <Descriptions column={{ xs: 1, sm: 2 }}>
                <Descriptions.Item label="邮箱">
                  {user.email}
                </Descriptions.Item>
                <Descriptions.Item label="姓名">
                  {user.name || "未填写"}
                </Descriptions.Item>
                <Descriptions.Item label="用户 ID">
                  <Typography.Text code copyable>
                    {user.id}
                  </Typography.Text>
                </Descriptions.Item>
                <Descriptions.Item label="登录来源">
                  {providerLabel(user.provider)}
                </Descriptions.Item>
                <Descriptions.Item label="注册时间">
                  {formatDateTimeSeconds(user.created_at)}
                </Descriptions.Item>
                <Descriptions.Item label="最近登录">
                  {formatDateTimeSeconds(user.last_login_at, "从未登录")}
                </Descriptions.Item>
              </Descriptions>
            </section>

            <section className="surface-panel">
              <div className="section-head">
                <div>
                  <h2>同步情况</h2>
                  <p>最近一次同步越新，说明客户端仍在使用这个账号。</p>
                </div>
                <Tag
                  color={
                    (syncSummary?.recent_sync_count ?? 0) > 0
                      ? "success"
                      : "warning"
                  }
                >
                  {(syncSummary?.recent_sync_count ?? 0) > 0
                    ? `近期同步 ${syncSummary?.recent_sync_count} 次`
                    : "近期未同步"}
                </Tag>
              </div>
              <Descriptions column={1}>
                <Descriptions.Item label="最近同步时间">
                  {formatDateTimeSeconds(
                    syncSummary?.last_sync_at ?? null,
                    "从未同步",
                  )}
                </Descriptions.Item>
                <Descriptions.Item label="近期同步次数">
                  {syncSummary?.recent_sync_count ?? 0} 次
                </Descriptions.Item>
              </Descriptions>
            </section>
          </div>

          <section className="surface-panel">
            <div className="section-head">
              <div>
                <h2>词库归属</h2>
                <p>这个账号当前可管理的词库。</p>
              </div>
              <Tag>{detail.deck_summaries.length} 个词库</Tag>
            </div>
            <Table
              rowKey="id"
              size="small"
              columns={deckColumns}
              dataSource={detail.deck_summaries}
              pagination={false}
              locale={{ emptyText: "这个账号还没有自己的词库。" }}
            />
          </section>
        </>
      ) : null}
    </div>
  );
}
