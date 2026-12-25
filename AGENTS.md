# AGENTS.md — foundation-panel 仓库注意事项

## packages/ 目录（已纳入版本库，注意例外）

- **`packages/panel-frontend-lib/`** — 旧前端栈（panel 原 src）的配置文件，是从仓库根目录
  **移动**过来的留档（不是删除后重写）。git 提交时 rename 检测会记录这次移动，
  `git log --follow packages/panel-frontend-lib/vite.config.js` 可追溯根目录时期的历史。
  仅作参考留档，不参与构建，不要恢复到仓库根目录。
  **后续同步规则（2026-12-24 拍板）**：上游对旧前端（src/，foundation-ui 栈）的改动，
  都可以同步到本目录留档，让留档跟上上游演进；同步后依旧不参与构建、不恢复到根目录。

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
- **easy-remote-client 仓库已废弃（2026-12-24 拍板）**：panel 不再与其保持任何代码/配置
  同步。此前「panel 与 client 双侧同步改」的习惯（easy_remote / devices / discovery /
  pairing / remote_client.ts 等同构副本）**即刻终止**——新需求只改 panel 侧，不要动
  `easy-remote` 仓库里的 `easy-remote-client`。注意 `easy-remote-svc`（被控端服务）不受
  此条影响，该改照改。
- **合并/变基时的 package 冲突取向（2026-12-24 拍板）**：上游（AlkaidLab）的 `src/` 前端已全量放弃，
  与之配套的上游 package.json（foundation-ui 等依赖）自然没有用处——`package.json` / `package-lock.json`
  冲突一律以本地 client 栈侧（`c2026.1204.62243` 一系）为准，不做并集、不取上游侧。
  `src-tauri/Cargo.lock` 不适用此规则，按 Rust 依赖实际需求解。
- Tauri 托盘菜单唯一来源是 client 前端 JS（`src-client` 侧），Rust 侧 `tray.rs` /
  `tray/popup_input.rs` 的挂菜单路径已废，勿恢复。
- Rust 侧依赖钉版：`src-tauri/Cargo.toml` 五个 tauri 插件用 `=` 精确版本，与 npm 包版本严格对齐，
  升级时两侧必须同步改。

## 发现子系统架构（2026-12-24 拍板并实施）

端口发现与物理 IP 优选**职责分离**，状态**全在内存**，名册不掺运行时状态：

- **职责**：端口发现（discover）= 权威事实来源，由被控端 svc 自己说了算（200 / 503
  `sunshine_not_running` / 503 `sunshine_not_installed`）；物理 IP 优选（TCP 探测）= panel 侧
  自主验证 `lan_ips` 候选。两者只在一个点耦合：**discover=Ok 是探测的前提**。
- **svc 侧**（`easy-remote-svc/src/proxy.rs`）：`discover_handler` 读 conf 拿基口后，
  请求本机 `https://127.0.0.1:{基口+1}` 探活（200ms 超时，**任何 HTTP 响应 = 活**，
  不看状态码）；连接/TLS 失败 = 503 `sunshine_not_running`。端口文件存在 ≠ Sunshine 在跑，
  只查文件会造成「装了就报 200」的假阳性。
- **panel 侧**（`src-tauri/src/easy_remote/runtime.rs`，新增模块）：运行时状态全在
  **进程内存**（per 虚拟 IP），**devices.json 回归纯名册**（hostname / virtual_ip /
  version / last_seen_at），不落任何端口/候选/探测字段。落盘只会读到过期快照。
- **调度器**（`easy_remote/mod.rs` 的 `discovery_scheduler`）：每 5s tick 对路由在线设备
  **无条件**发 discover（无快慢通道、无退避表）；物理探测挂在同一循环上，按设备自己的
  `next_probe_at` 节拍走，失败退避 5→10→20→…→**600s 封顶**（两端常年不同局域网是常态，
  600s 稳态约 10 分钟一探，同时保留「IP 不变但可达性无声变化」的自愈兜底）。
- **候选比对**：discover 下发的 `lan_ips` 与上一轮不同 → `probe_fails = 0` +
  `next_probe_at = now`（当轮重探）；**相同 → 探测状态完全不动**（退避继续爬，不被
  discover 打断——这是防止「discover 每 5s 清零退避 → 探测永远 5s 一探」的关键）。
- **动作路径**（配对 / 进入桌面）读内存态：在途（首轮 discover ≤3s 未回）→ 等它回来
  （上限 4s）；终态非 Ok → 给对应文案（未启动 / 未安装 / 无响应）；内存里没这台设备
  → 现查一次 discover 兜底。
- **network_name 不存**：产品是单网络设计（被控端 `data.json` 的 `direct` 只有一套
  网络名/密钥），discover 命中的必然是唯一那套，逐设备存网络名没有索引对象可言。

