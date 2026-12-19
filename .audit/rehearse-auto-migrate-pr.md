## 改了什么

rehearse-backend 现在在服务启动、开始接流量前自动应用未执行的数据库迁移；迁移失败会让服务启动失败。这样新环境不会因为忘记执行 `migrate up` 而出现 `/health` 正常但用户设置接口返回 500 的情况。

## 门禁

- [x] `rehearse-backend/` 改了 → `cd rehearse-backend && make check`
- [ ] `rehearse-app/` 改了 → `cd rehearse-app && npm test`（17 个文件 / 75 个测试）
- [ ] `website-rs/` 改了 → `scripts/check-rust.sh`
- [ ] 设计稿跟着改了（换库 / 改路由 / 改契约时**必须**改 `docs/superpowers/specs/`）

## 跨 App 同步（设计稿 §8.4）

本次没有动 rehearse-app 或 moyan-app 中必须同步的文件。

- [x] 本次**没有**动「必须同步」里的文件
- [ ] 或者：动了，且**同一批**改了另一个 App 的同名文件
- [ ] 或者：故意不同步，理由写在提交信息里

## 契约

本次没有改 HTTP 字段或路径。

- [x] 如果改了 HTTP 字段/路径：`rehearse-backend/internal/model/*.go` 与 `rehearse-app/src/lib/rehearse-types.ts` **两边都改了**
