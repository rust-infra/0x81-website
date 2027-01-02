# Expo HAS CHANGED

Read the exact versioned docs at https://docs.expo.dev/versions/v57.0.0/ before writing any code.

---

# rehearse-app

职演（Rehearse）的 App。**从 `moyan-app` 复制而来**，不是共享包——两个 App 独立发版。
该同步什么、可以漂移什么，见 `SYNC.md`（动 `lib/api*.ts` / `lib/auth.tsx` 之前先读它）。

设计稿：`design/index.html`（18 屏，3 套主题，深链 `?only=N`）。
产品与接口的设计文档在仓库根的 `docs/superpowers/specs/2026-10-02-rehearse-design.md`。

## 跑测试

```sh
npm ci             # ⚠️ 必须用 ci，不要用 install（见下）
npm test           # tsc -p tsconfig.test.json && node --test .test-dist/lib/*.test.js
npm run typecheck  # tsc --noEmit —— 覆盖全部 .ts/.tsx
```

⚠️ `npm test` 只编译 `src/lib/**/*.ts`（纯逻辑那层）。**屏幕与组件（`.tsx`）不在它的
include 里**——所以删错一个组件、或改了 props 没跟上，`npm test` 全绿也发现不了。
改过 `src/app/` 或 `src/components/` 之后要额外跑 `npm run typecheck`。

**20 个测试文件 / 92 个测试**，纯 TypeScript + Node 内置 test runner，不需要 metro / jest，
也不需要模拟器——`lib/` 那一层是纯逻辑，改完立刻能验。

⚠️ **`npm install` 会失败**：`react-dom@19.3.0` 要求 peer `react@^19.3.0`，而本项目钉的是
`react@19.2.3`，直接 ERESOLVE。`package-lock.json` 里有已解析好的组合，所以用 `npm ci`
（它按 lock 装，不做 peer 解析）。

## 几个容易踩的地方

- **业务、RPC 网关与认证是三个进程**：业务 `/api/rehearse/*` 是
  `micro-rehearse-backend`（本地 4324），RPC 走 `micro-gateway` 的 `/api/v1`
  （本地 8080），登录走 `micro-auth-backend`（本地映射 4329 → 容器 4326）。
  `lib/config.ts` 里 `getApiBase()` / `getMicroBase()` / `getAuthBase()` 的回落必须分开写。
- **线上契约的权威是 `micro-rehearse-backend/proto/rehearse/v1/*.proto`**。UI 内部仍保持
  snake_case 类型；请求/响应在 `lib/rehearse-wire.ts` 做 camelCase 协议映射，业务错误由
  `microRequestWithDeps` 按 `result.errCode` 转成 `ApiError`（`status = errCode / 100`）。
- **中文演练还没做**（阶段 7）。`language: 'zh-CN'` 现在会拿到 400，预置场景里有 2 个默认
  语言是 `zh-CN`——客户端开始会话时要覆盖成 `en-*`。
- **Web / Telegram Mini App 走 `npm run build:web`**（`expo export --platform web` +
  `scripts/patch-web-html.mjs`）。⚠️ SPA 导出**不会读取 `app/+html.tsx`**（那个文件只在
  static / server rendering 下生效），Telegram SDK 与 viewport 是导出后注入的——别再往
  `+html.tsx` 里加东西，否则它不会进产物。
