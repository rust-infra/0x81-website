# moyan-web

墨言打字训练前端（Vite + React + Caddy）。只保留：

- `/type`：打字训练
- `/mistakes`：错题本
- `/login`：统一登录

根路径 `/` 重定向到 `/type`。词库读取、打字同步、续训、统计和错题本全部通过
`micro-gateway` 的 `/api/v1` 调用 `micro-inkspeak-backend`；登录仍同源走
`micro-auth-backend` 的 `/api/auth/*`。

## 本地开发

```bash
docker compose up -d moyan-postgres micro-inkspeak-backend micro-auth-backend micro-gateway

cd moyan-web
npm install
# .env.local：VITE_SERVER_MODE=1（Vite 已把 /api/v1 和 /api/auth 代理到本地服务）
npm run dev
```

## 校验

```bash
npm run check
npm test
npm run build
```
