import { useAdminAuth } from "@/auth/AdminAuthContext";
import {
  BookOutlined,
  CloseOutlined,
  CloudDownloadOutlined,
  DatabaseOutlined,
  ImportOutlined,
  LockOutlined,
  MenuOutlined,
  SettingOutlined,
  UserOutlined,
} from "@ant-design/icons";
import { Button, Drawer, Grid, Layout, Menu } from "antd";
import { useEffect, useState } from "react";
import { Navigate, Outlet, useLocation, useNavigate } from "react-router-dom";

const { Header, Sider, Content } = Layout;
const { useBreakpoint } = Grid;

const menuItems = [
  {
    key: "/decks",
    icon: <BookOutlined />,
    label: "系统卡组",
  },
  {
    key: "/import",
    icon: <ImportOutlined />,
    label: "导入导出",
  },
  {
    key: "/collect",
    icon: <CloudDownloadOutlined />,
    label: "数据采集",
  },
  {
    key: "/settings",
    icon: <SettingOutlined />,
    label: "设置",
  },
  {
    key: "/configs",
    icon: <DatabaseOutlined />,
    label: "配置管理",
  },
  {
    key: "/users",
    icon: <UserOutlined />,
    label: "用户管理",
  },
];

function selectedMenuKey(pathname: string): string {
  if (pathname.startsWith("/decks")) {
    return "/decks";
  }
  if (pathname.startsWith("/import")) {
    return "/import";
  }
  if (pathname.startsWith("/collect")) {
    return "/collect";
  }
  if (pathname.startsWith("/settings")) {
    return "/settings";
  }
  if (pathname.startsWith("/configs")) {
    return "/configs";
  }
  if (pathname.startsWith("/users")) {
    return "/users";
  }
  return pathname;
}

function SidebarContent({
  selectedKey,
  onSelect,
  onClose,
}: {
  selectedKey: string;
  onSelect: (key: string) => void;
  onClose?: () => void;
}) {
  return (
    <div className="admin-sidebar">
      <div className="admin-brand">
        <span className="admin-brand__mark" aria-hidden="true">
          墨
        </span>
        <div className="admin-brand__copy">
          <span className="admin-brand__name">墨言</span>
          <span className="admin-brand__sub">管理后台</span>
        </div>
        {onClose ? (
          <Button
            type="text"
            className="admin-sidebar__close"
            icon={<CloseOutlined />}
            aria-label="关闭导航"
            onClick={onClose}
          />
        ) : null}
      </div>

      <Menu
        className="admin-menu"
        theme="dark"
        mode="inline"
        aria-label="管理导航"
        selectedKeys={[selectedKey]}
        items={menuItems}
        onClick={({ key }) => onSelect(key)}
      />
    </div>
  );
}

export default function AdminLayout() {
  const { token, logout } = useAdminAuth();
  const location = useLocation();
  const navigate = useNavigate();
  const screens = useBreakpoint();
  const [mobileNavOpen, setMobileNavOpen] = useState(false);
  const isDesktop = screens.lg ?? true;
  const selectedKey = selectedMenuKey(location.pathname);
  const currentLabel =
    menuItems.find((item) => item.key === selectedKey)?.label ?? "管理后台";

  useEffect(() => {
    setMobileNavOpen(false);
  }, [location.pathname]);

  if (!token) {
    return <Navigate to="/login" replace state={{ from: location }} />;
  }

  const handleLock = () => {
    logout();
    navigate("/login", { replace: true });
  };

  const handleNavigate = (key: string) => {
    navigate(key);
    setMobileNavOpen(false);
  };

  return (
    <Layout className="admin-shell">
      {isDesktop ? (
        <Sider
          width={236}
          theme="dark"
          trigger={null}
          className="admin-sider"
        >
          <SidebarContent
            selectedKey={selectedKey}
            onSelect={handleNavigate}
          />
        </Sider>
      ) : (
        <Drawer
          placement="left"
          width={272}
          open={mobileNavOpen}
          onClose={() => setMobileNavOpen(false)}
          closable={false}
          styles={{
            body: { padding: 0, background: "var(--admin-sider)" },
          }}
        >
          <SidebarContent
            selectedKey={selectedKey}
            onSelect={handleNavigate}
            onClose={() => setMobileNavOpen(false)}
          />
        </Drawer>
      )}

      <Layout className="admin-main">
        <Header className="admin-header">
          <div className="admin-header__left">
            {!isDesktop ? (
              <Button
                type="text"
                className="admin-header__menu"
                icon={<MenuOutlined />}
                aria-label="打开导航"
                onClick={() => setMobileNavOpen(true)}
              />
            ) : null}
            <nav className="admin-breadcrumb" aria-label="当前位置">
              <span className="admin-breadcrumb__root">墨言</span>
              <span className="admin-breadcrumb__sep" aria-hidden="true">
                /
              </span>
              <span className="admin-breadcrumb__current">{currentLabel}</span>
            </nav>
          </div>
          <Button
            className="admin-header__lock"
            icon={<LockOutlined />}
            onClick={handleLock}
          >
            锁定
          </Button>
        </Header>
        <Content className="admin-content">
          <Outlet />
        </Content>
      </Layout>
    </Layout>
  );
}
