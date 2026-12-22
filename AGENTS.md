# AGENTS.md — foundation-panel 仓库注意事项

## packages/ 目录（已纳入版本库，注意例外）

- **`packages/panel-frontend-lib/`** — 旧前端栈（panel 原 src）的配置文件，是从仓库根目录
  **移动**过来的留档（不是删除后重写）。git 提交时 rename 检测会记录这次移动，
  `git log --follow packages/panel-frontend-lib/vite.config.js` 可追溯根目录时期的历史。
  仅作参考留档，不参与构建，不要恢复到仓库根目录。

- **`packages/easytier-frontend-lib/`** — easytier-frontend-lib 的本地副本（原为
  `easy-remote-client/packages/easytier-frontend-lib` 的 `file:` 软链依赖，已本地化），**已提交进库**：
  - `node_modules` 被根 .gitignore 全局规则排除；
  - `dist/` 显式重新纳入（根 .gitignore 的 `!packages/easytier-frontend-lib/dist/`），因为 lib 的
    main/exports 指向 `./dist/*`，不提交则 fresh clone 后 npm install 解析失败；
  - 与 easy-remote-client 里的原件已分叉，改 lib 在 panel 侧改，反向同步需手动。

- **`packages/easytier-frontend-lib/`** — easytier-frontend-lib 的本地副本（原为
  `easy-remote-client/packages/easytier-frontend-lib` 的 `file:` 软链依赖，已本地化），**已提交进库**：
  - `node_modules` 被根 .gitignore 全局规则排除；
  - `dist/` 显式重新纳入（根 .gitignore 的 `!packages/easytier-frontend-lib/dist/`），因为 lib 的
    main/exports 指向 `./dist/*`，不提交则 fresh clone 后 npm install 解析失败；
  - 与 easy-remote-client 里的原件已分叉，改 lib 在 panel 侧改，反向同步需手动。

## 前端栈现状

- 现行前端 = `src-client/`（从 easy-remote-client 迁入的 Vue 栈），构建入口 `vite.config.ts` + `index.html`。
- `src/` 是 panel 旧前端，已还原到未迁移状态、保留闲置，不再维护。
- Tauri 托盘菜单唯一来源是 client 前端 JS（`src-client` 侧），Rust 侧 `tray.rs` /
  `tray/popup_input.rs` 的挂菜单路径已废，勿恢复。
- Rust 侧依赖钉版：`src-tauri/Cargo.toml` 五个 tauri 插件用 `=` 精确版本，与 npm 包版本严格对齐，
  升级时两侧必须同步改。
