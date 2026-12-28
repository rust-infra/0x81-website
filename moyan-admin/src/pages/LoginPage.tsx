import { pingAdmin } from "@/api/admin";
import { useAdminAuth } from "@/auth/AdminAuthContext";
import { LockOutlined } from "@ant-design/icons";
import { Alert, Button, Form, Input } from "antd";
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
    return <Navigate to="/today" replace />;
  }

  const onFinish = async (values: LoginFormValues) => {
    setSubmitting(true);
    setError(null);

    try {
      await pingAdmin(values.token.trim());
      login(values.token.trim());
      navigate("/today", { replace: true });
    } catch (err) {
      setError(err instanceof Error ? err.message : "登录失败");
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <main className="login-page">
      <section className="login-card" aria-labelledby="login-title">
        <div className="admin-brand admin-brand--login">
          <span className="admin-brand__mark" aria-hidden="true">
            墨
          </span>
          <div className="admin-brand__copy">
            <span className="admin-brand__name">墨言</span>
            <span className="admin-brand__sub">管理后台</span>
          </div>
        </div>

        <div className="login-card__copy">
          <h1 id="login-title" className="login-title">
            进入管理后台
          </h1>
          <p className="login-subtitle">
            输入管理员令牌，管理词库、视频采集与服务配置。
          </p>
        </div>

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
              placeholder="输入管理员令牌"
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
              进入后台
            </Button>
          </Form.Item>
        </Form>
      </section>
    </main>
  );
}
