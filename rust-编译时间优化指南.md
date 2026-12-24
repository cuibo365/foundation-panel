# Rust 项目编译时间优化指南

> 基于 rayburst、EasyTier（easy-remote-client）、foundation-panel 三个真实项目的实测数据沉淀。
> 核心原则：**先测后改**。每次优化前先跑诊断拿到数据，按收益排序动手，不做无效劳动。

---

## 0. 诊断先行：别猜，先跑 --timings

```cmd
cd <项目>\src-tauri
cargo build --timings
```

报告生成在 `target\cargo-timings\cargo-timing.html`，浏览器打开看三样东西：

| 看什么 | 在哪看 | 结论怎么下 |
|---|---|---|
| 墙钟总时长 / Fresh / Dirty 单元数 | 顶部摘要表 | Fresh 多 Dirty 少 = 缓存健康；Dirty=1 且耗时长 = 单 crate 瓶颈 |
| 单元耗时排行 | 条形图 / `UNIT_DATA` | 找出最长的几根条，它们就是优化目标 |
| 并发度 | 时间轴上条形重叠程度 | 大量条形挤在开头 = 并行健康；后段只剩一根长条 = 串行瓶颈 |

**常见误区**：`--timings` 只是观测开关，不改变 profile、**不会**让缓存失效。2026-12-22 曾把「rustup 双环境重复下载 toolchain」误判成 `--timings` 不复用缓存——实际是两个终端用了不同的 `RUSTUP_HOME`（见 §5 踩坑 3）。

---

## 1. 优化清单（按实测收益排序）

### ① 杀毒软件信任目录 —— 零成本，可能省 30%+

rustc 全量构建要写几百个 `.rlib`/`.d`/目标文件，火绒/Defender 实时扫描逐个拦，Windows 上吃掉构建时间 30%~50% 很常见。

**做法**：把以下目录加进火绒（安全设置 → 病毒防护 → 信任目录）或 Defender 排除项：

```
<项目>\src-tauri\target
<全局 cargo home>\registry
<全局 cargo home>\git
```

自编译产物加白名单不影响安全性。已在 foundation-panel 项目验证。

### ② dev profile 关优化 —— 实测 -82%（231s → 41s）

**foundation-panel 实测数据（2026-12-22）**：`sunshine-gui` bin 单元 231.41s → **41.07s**，墙钟 233s → 68s。

```toml
[profile.dev]
opt-level = 0        # 231s 的大头是 opt-level=1 的 LLVM 优化 pass，不是前端
debug = "line-tables-only"   # 行号表保留：panic 回溯仍能定位源码行
```

**重要认知修正**：单 crate 慢的大头往往不是「前端类型检查单线程」，而是优化 pass。8.77 万行 bin 从 opt-level=1 改 0 直接省 190 秒，类型检查本身只占十几秒。

**代价**：dev 模式下热路径（串流/编码）跑得慢——但 dev 本来就是调试用，可接受。
**注意**：改 profile 会让该 profile 的缓存**全部失效**（833 个单元重编一遍），选空闲时间改，一次改到位。

### ③ 生成代码/FFI crate 关调试信息 —— 省几百 MB target + 编译提速

windows 系和 prost 生成代码的调试信息毫无用处：

```toml
[profile.dev.package.windows]
debug = false
[profile.dev.package.windows-sys]
debug = false
[profile.dev.package.windows-core]
debug = false
[profile.dev.package.easytier-proto]   # prost/pbjson 生成代码，同理由
debug = false
```

三个项目均已配置（foundation-panel、easy-remote-client workspace）。

**更激进的版本（rayburst）**：`[profile.dev] debug = false` 整体关掉——省 ~1.2 GB pdb。代价是调试器看不了变量（行号仍在回溯里）。按需选择：**经常打断点用 `line-tables-only`，只用日志调试用 `false`**。

### ④ release 分层：日常构建与交付产物分离 —— 链接 10min → 1min

**easy-remote-client 实测**：fat LTO + codegen-units=1 每次链接 10 分钟，改 thin + 16 后约 1 分钟。

```toml
# 日常 release：快
[profile.release]
lto = "thin"
codegen-units = 16

# 交付档：发版才跑，独立缓存，不污染 release 的增量状态
[profile.release-lto]
inherits = "release"
lto = true             # fat
codegen-units = 1
```

构建交付档用 `cargo build --profile release-lto`，产物落 `target\release-lto\`。
**原则：把「极限优化」放进独立 profile 跑一次即可，别让它占用日常构建路径。**

### ⑤ 拆 workspace crate —— 根治增量编译，结构性质变

原理（2026-12-22 在 foundation-panel 上核实）：

- **泛型单态化全积压在最终 bin**：依赖库的泛型函数编译时只做类型检查，真正的实例化发生在使用它们的 bin 里——这是 bin 单元独大的隐藏成本
- **只有 bin 要链接**：几百个 rlib 揉成一个 exe 是 lib 不用付的成本
- **rustc 前端耗时随 crate 体量超线性增长**：8.77 万行一个 crate ≫ 拆成 100 个小 crate 的总耗时

**拆完的效果**：改一行代码只重编受影响的子 crate（秒级），而不是整个 bin（41s）。对 tauri 项目，常见的切法是 UI/Tauri 胶水、业务逻辑、工具层分层。

**判断标准**：`--timings` 里 Dirty=1 且全是 bin、或增量改动总是拖整个 bin → 该拆了。

### ⑥ 链接器：确认用的是 rust-lld

MSVC target 下在 `.cargo/config.toml` 里配（现代 rustc 默认已带，确认一下即可）。链接已是独立进程且高度并行，一般不是首要瓶颈——**先做 ①②④ 再考虑它**。

---

## 2. 三个项目实配对照

| 项 | rayburst | easy-remote-client | foundation-panel |
|---|---|---|---|
| dev opt-level | 0（默认未设） | 未设 | **0（实测 231s→41s）** |
| dev debug | **false**（省 1.2GB） | 2（保留断点） | line-tables-only |
| 生成代码 debug=false | windows-sys 可加 | easytier-proto | windows×3 + easytier-proto |
| release | 默认 | thin + 16（实测 10min→1min） | thin + 16 + opt-level="s" |
| release-lto 交付档 | — | fat + 1 | fat + 1 |
| 杀软信任目录 | 建议加 | 建议加 | 已加（火绒） |
| 结构 | workspace（lib+bin） | workspace（client+svc+proto） | 单 crate bin（待拆） |

---

## 3. 决策流程（下次照此执行，不再试错）

```
构建慢
 ├─ 先跑 cargo build --timings，看 Fresh/Dirty 比例
 ├─ Fresh=0 全量慢？
 │    ├─ 杀软信任目录加了吗？（§1-①）
 │    ├─ dev opt-level=0 了吗？（§1-②）
 │    ├─ 生成代码 debug=false 了吗？（§1-③）
 │    └─ 都做了 → 看 --timings 热榜，是哪个单元慢
 ├─ 增量也慢（改一行要等几分钟）？
 │    ├─ Dirty 里是不是永远有那个大 bin？→ 拆 crate（§1-⑤）
 │    └─ 链接占比高？→ 确认 rust-lld（§1-⑥）
 └─ release 慢？→ 该走分层了（§1-④），别动日常路径
```

**每次只改一个变量，改完重跑 --timings 对比**——否则不知道哪个改动生效，白折腾。

---

## 4. 日常习惯

- **写代码用 `cargo check`，攒一波再 `cargo build`**：check 只做前端不做 codegen+链接，通常快 2~3 倍，用它盯错误
- **别频繁动 profile**：任何 profile 变更 = 该 profile 缓存全失效 = 一次全量重编（约几分钟，833 个单元）
- **开发工具链只装一套**：确认所有终端用同一个 `RUSTUP_HOME`/`CARGO_HOME`（见踩坑 3）
- **杀软白名单一次配好**，新项目 target 目录记得追加

---

## 5. 踩坑记录（真实发生过的，别再踩）

1. **Cargo.toml `[env]` 不传给 build script**（cargo 1.100 最小实验实证）。protoc 这类 build script 依赖只能走**系统环境变量**：`setx PROTOC "D:\...\protoc.exe"`（setx 后需新开终端生效）。业务 Cargo.toml 里写 `[env]` 给 build script 用是无效方案。

2. **`prost-wkt-types` 等依赖全量重编时才暴露 build script 依赖**（protoc）。之前缓存掩盖了问题；profile 一改全量重编，坑就现形。机器上已备 `D:\workspace-buddy\environment\tools\protoc\bin\protoc.exe`（libprotoc 29.3）。

3. **双 rustup 环境重复下载**：脚本（如 dev.bat 用 `environment\foundation-panel\rustup`）和裸 cmd（用 `environment\tools\rustup`）是两个 rustup home，各自维护 toolchain 缓存，会重复下载。`echo %RUSTUP_HOME%` 查清再用。

4. **tauri dev 模式的 `frontendDist` 校验**：`generate_context!` 编译期检查 `frontendDist` 路径存在，dev 不产 dist（走 vite dev server）→ 空目录或先 `npm run build` 一次可解，与编译优化无关但会挡路。

5. **Windows 下整目录 rename 偶发失败**：清理 target 子目录时逐项 `mv`/`rm`，别赌整目录 rename。

---

## 6. 收益速查表（本项目群实测）

| 措施 | 实测收益 | 项目 | 日期 |
|---|---|---|---|
| dev opt-level 1→0 | bin 231s→41s（-82%） | foundation-panel | 2026-12-22 |
| release fat LTO+1 → thin+16 | 链接 10min→1min | easy-remote-client | — |
| dev debug=false | 省 ~1.2 GB pdb | rayburst | — |
| 杀软信任目录 | 预期 30%+（未单独量化） | foundation-panel | 2026-12-22 |
| 拆 workspace crate | 增量从整个 bin 缩到子 crate（未实施） | foundation-panel | 待做 |
