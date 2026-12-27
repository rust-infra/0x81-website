import { pingAdmin } from "@/api/admin";
import { useAdminAuth } from "@/auth/AdminAuthContext";
import { LockOutlined } from "@ant-design/icons";
import { Alert, Button, Form, Input, Typography } from "antd";
import { useState } from "react";
import { Navigate, useNavigate } from "react-router-dom";

type LoginFormValues = {
  token: string;
};

export default function LoginPage() {
  const { token, login } = useAdminAuth();
  const navigate = useNavigate();
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  if (token) {
    return <Navigate to="/decks" replace />;
  }

  const onFinish = async (values: LoginFormValues) => {
    setSubmitting(true);
    setError(null);

    try {
      await pingAdmin(values.token.trim());
      login(values.token.trim());
      navigate("/decks", { replace: true });
    } catch (err) {
      setError(err instanceof Error ? err.message : "登录失败");
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <main className="login-page">
      <div className="login-shell">
        <section className="login-brand-panel" aria-label="墨言管理后台">
          <div className="admin-brand admin-brand--login">
            <span className="admin-brand__mark" aria-hidden="true">
              墨
            </span>
            <div className="admin-brand__copy">
              <span className="admin-brand__name">墨言</span>
              <span className="admin-brand__sub">管理后台</span>
            </div>
          </div>

          <div className="login-brand-panel__body">
            <Typography.Title level={1} className="login-brand-title">
              墨言
            </Typography.Title>
            <Typography.Paragraph className="login-brand-copy">
              词库、用户与运行配置的管理控制台。
            </Typography.Paragraph>
          </div>

          <Typography.Text className="login-brand-note">
            使用 ADMIN_TOKEN 解锁
          </Typography.Text>
        </section>

        <section className="login-form-panel">
          <div className="login-mobile-brand">
            <span className="admin-brand__mark" aria-hidden="true">
              墨
            </span>
            <span className="admin-brand__name">墨言</span>
          </div>

          <div className="login-form-inner">
            <Typography.Title level={2} className="login-title">
              解锁管理后台
            </Typography.Title>
            <Typography.Paragraph
              type="secondary"
              className="login-subtitle"
            >
              输入 ADMIN_TOKEN 解锁管理控制台
            </Typography.Paragraph>

            {error ? (
              <Alert
                type="error"
                message={error}
                showIcon
                style={{ marginBottom: 18 }}
              />
            ) : null}

            <Form
              layout="vertical"
              onFinish={onFinish}
              autoComplete="off"
              requiredMark={false}
            >
              <Form.Item
                name="token"
                label="管理员令牌"
                rules={[{ required: true, message: "请输入管理员令牌" }]}
              >
                <Input.Password
                  prefix={<LockOutlined />}
                  placeholder="ADMIN_TOKEN"
                  size="large"
                />
              </Form.Item>
              <Form.Item style={{ marginBottom: 0 }}>
                <Button
                  type="primary"
                  htmlType="submit"
                  block
                  loading={submitting}
                  size="large"
                >
                  解锁
                </Button>
              </Form.Item>
            </Form>
          </div>
        </section>
      </div>
    </main>
  );
}
