# PLUS 本地变更清单与上游同步

PLUS 指本仓库相对上游 [spacering-net/codeg](https://github.com/spacering-net/codeg)
的全部自有改动。本文档回答两个问题：上游更新了怎么跟进；本地改了什么、为什么存在。

没有这份清单，半年后没人敢动任何一条补丁。

## 同步机制：merge 流

- `main` = `upstream/main` + 本地 commit（含合并节点），不另设集成分支
- `plugins` 为封存分支，不参与日常同步；将来启用时 `git merge main`（其 40 个
  commit 落后上游较多，也可按需改走 rebase）
- 同步一条命令：`node scripts/sync-upstream.mjs`（fetch → merge → 冲突指引）
- `rerere.enabled = true`：相同冲突自动复用历史解法
- `remote.pushDefault = origin`：fetch/pull 面向上游，push 面向 fork（ijry/YoYoCode）

### 方案取舍

| 方案 | 适合 | 不适合 |
| --- | --- | --- |
| rebase | 本地 ≤ ~10 个小 commit | commit 多了每次逐个解冲突、SHA 全改写、必须 force push |
| **merge（采用）** | 本地功能成体系、长期演进 | 历史带合并节点（可接受） |
| patch 文件 | 无 git 历史的构建环境（如 Docker 构建期注入品牌） | 冲突无三方上下文、一断全断，只作补充不当主力 |

### 降低冲突面的规则（比 git 机制更重要）

1. **增量式落位**：自有功能放新文件/新组件，与上游的接线点压缩到一行
   import/注册，不改上游函数内部。
2. **品牌字段构建期注入**：包名、软件名、图标、identifier、updater 这类高频
   冲突字段不直接 patch 文件内容，改为构建期注入，见
   `scripts/apply-plus-identity.mjs` 与下文「PLUS 产品身份」。
3. **每个本地 commit 登记到下表**：同步冲突时逐条核对"这个差异还要不要"。

## 0.60.0 上游同步（2026-12-29）

- 合并上游正式版 `v0.60.0`（`f82f65ee0`），保留 PLUS 的消息队列、定时发送、
  模型切换、截图、漫剧和 MCode / Tailscale Funnel 入口。漫剧配音与输入法无关。
- 聊天、个人助手与任务输入统一使用上游语音功能，偏好设置在「语音输入」。
  不再维护独立的识别命令、模型准备流程和下载状态栏。
- 保留上游包名 `codeg-speech`，进程和独立安装目录改为 `yoyocode-speech`，
  防止与上游同机安装时互相覆盖或误停进程。指定引擎路径用 `YOYOCODE_SPEECH_BIN`，
  不读取上游的 `CODEG_SPEECH_BIN`。发布由 `speech.yml` 产出；
  本地需要真实引擎时运行 `pnpm tauri:prepare-sidecars --speech`。macOS
  发布单独签名引擎，只有主应用持有麦克风权限。

## 0.53.0 上游同步（2026-12-09）

- 合并准确上游标签 `v0.53.0`，沿用其 14-member Cargo workspace，保留 PLUS
  自研能力，不以较新的 `upstream/main` 代替本次版本。
- `apps/codeg-{cli,mcp,computer-helper}` 为独立程序包；实际发布二进制仍为
  `yoyo-cli`、`yoyocode-mcp`、`codeg-computer-helper`，服务器仍为
  `yoyocode-server`。品牌、签名、更新地址继续在发布构建期注入。
- 队列自治发送、暂停/恢复、一次性定时发送、模型切换历史、授权中断恢复与
  漫剧媒体功能迁入对应核心/ACP/work/personal-agent crate。共享模型、诊断
  脱敏、时间线投影、分页和 compact 策略下沉，避免反向 crate 依赖。
- 截图缓存/分块收集器由 helper 库共享，原生 macOS 捕获仍只在 helper 的
  `exec` feature 下编译；不因拆包而把原生屏幕捕获链接进主应用。
- 保留 `.yoyocode`、`YOYOCODE_HOME`、数据库及 WAL/SHM 的旧路径迁移，写入
  `yoyocode://` 并继续读取旧 `codeg://` 链接。保留取消平铺的路由状态修复。
- `Cargo.lock` 保留上游已有依赖的精确版本，仅补入本地功能依赖。
- 前端 TypeScript 与 Tailwind 扫描不进入本机链接的独立 `mcode-app`；不改动
  链接目标仓库。平铺、队列、模型切换及漫剧的本地回归测试继续保留。

## 补丁台账

| commit | 主题 | 冲突面 | 何时可删 | 说明 |
| --- | --- | --- | --- | --- |
| `c937df5f7` | 上游同步机制 + 本文档 | `.gitignore`、`docs/`、`scripts/` | 永不 | 基础设施，预期不冲突 |
| （身份注入 commit） | PLUS 产品身份构建期注入 | 仅新增 `scripts/` 文件 | 永不 —— fork 存在就需要 | 见下文 |
| 本 commit | CI 发布流水线接入身份注入 | `.github/workflows/release.yml`（上游文件，上游改动时需手动合并，低频） | 永不 —— fork 发布就需要 | 见下文「CI 发布」 |
| （品牌 commit） | 品牌 → YoYoCode：logo / 显示名 / README | `public/icon*.svg`、`src-tauri/icons/`、`src/app/favicon.ico`、`README.md`、`docs/readme/`×9 | 永不 —— fork 品牌就是需要 | 赞助段已删；显示名与仓库 slug 统一为 YoYoCode（原 Go 项目让出名字后改名 GoCode）；上游动这些文件时需手动合并 |
| （CLI/端口 commit） | 命令行改 `yoyo-cli` + Web 端口默认 18080 | `Cargo.toml`、`src/bin/yoyo_cli.rs`、`cli_run/`（shim/command_tool/hello 等）、`bin/codeg_server.rs`、`tauri.conf.json`、`prepare-sidecars.mjs`、`release.yml`、install 脚本、`Dockerfile`、`src-tauri/windows/installer-hooks.nsh`、`src/components/settings/cli-access-settings.tsx`（示例命令 + 测试）、`src/i18n/messages/`×10（cliAccess* 文案）、`docs/cli.md`、README×10 | 永不 —— fork 品牌就是需要 | 握手域串 `codeg-cli-hello` 保留（CLI↔运行时协议，两端同版才可改）；DB `source=cli` 与 `CODEG_CLI` env 名不变；2026-11-15 补漏：前端硬编码文案/示例命令、Dockerfile 的 `--bin`/`COPY`、NSIS 的 exe 名曾仍写 `codeg-cli` / `codeg-mcp.exe`，已统一为 `yoyo-cli` / `yoyocode-mcp`；上游动这些文件时需手动合并 |
| （MCP commit） | `codeg-mcp` → `yoyocode-mcp`：二进制/注入的 MCP server 名/工具名匹配/前端解析 | `src-tauri/`（companion、注入、mention 解析、测试夹具）、`src/` 前端 65 文件（normalization 表、卡片、settings、i18n×10） | 永不 —— fork 品牌就是需要 | 前端 normalizeToolName 的后缀规则 server 名无关，旧会话的 `mcp__codeg-mcp__*` 天然兼容；上游动这些文件时需手动合并 |
| （体验 commit） | 「关于」设置页 + Web 服务移动端区块 | `settings-shell.tsx`（导航）、`about-settings.tsx`、`about-logo-animation.tsx`、`app/settings/about/`、`web-service-settings.tsx`、i18n×10、README×11、`public/logo/animation/` | 永不 —— fork 品牌就是需要 | 关于页含对上游 Codeg 的致谢与仓库/文档链接；Web 服务页新增移动端远程管理入口（getmcode.lingyun.net）；2026-11-15 补：关于页把「本仓库 / App 端连接 / 上游 Codeg」拆成三组链接，顶部换成动态 Lottie 水母徽标，README×11 里仍指向上游文档的 2 处移动端链接统一为 `getmcode.lingyun.net` 并在顶部加 App 入口；上游动这些文件时需手动合并 |

### 队列扣留、端口迁移与品牌图标（v0.44.0-plus.1）

- `f0645f2cc`：手动停止回合时扣住消息队列。取消来源按 `by_user` 归因（自动化 / 工作任务 / CLI 运行不触发）；`message_queue_state` 新增 `hold` 列承载扣留状态，`can_drain` 增加 `hold IS NULL`；新增 `message_queue_release_hold` 与 `message_queue_send_now` 两个命令（Tauri + HTTP + router）；扣留期间输入框直发绕过队列尾随，下一回合成功完成后自动解除。冲突面：`db/migration/mod.rs`、`db/service/message_queue_control_service.rs`、`acp/{manager,connection,session_state,message_queue_drain}.rs`、`commands/message_queue.rs`、`web/{router,handlers/message_queue}.rs`、`chat/message-queue-display.tsx`、`conversation-detail-panel.tsx`、i18n×10。
- `fbec51004`：Web 服务默认端口 3080/18080 → **18989**；MCode 连接配置码携带宿主机主机名。冲突面：`Dockerfile*`、`docker-compose.yml`、`install.{sh,ps1}`、`bin/codeg_server.rs`、`cli/args.rs`、`web/mod.rs`（上游同期新增绑定地址选择器，需与其 `bind_host` 字段缝合）、`web-service-settings.tsx`、`mcode-config-code.ts`、README×10、docs。
- `e371b4874`：`feedback.enabled` 默认改为开启，与 `question.enabled` 一致。
- `297863f12`：续跑回合被受理（`resuming`）后隐藏中断横幅；`resume_requested` 期间保留，因为此时禁用按钮是点击的唯一反馈。
- 2026-11-17：`paused`（上一任务因错误中断）下的**直接发送**不再入队。此前 `handleSend` 对任何非 `open` 状态一律 `mqEnqueue`，草稿排在只有横幅按钮才能解除的闸门后面，用户不打字就没法继续；现在暂停只拦队列不拦对话，`begin_attempt` 同事务受理直发并广播 `message-queue://state` 让横幅立即消失，失败则把这条用户消息记为新的 failed attempt 重新暂停，成功则放开队列。`resume_requested`/`resuming` 仍入队（会话会拒绝第二个回合），暂停期间直发也跳过 FIFO 尾随。冲突面：`db/service/message_queue_control_service.rs`（`QueueTurnAttempt.pause_lifted`）、`acp/manager.rs`（受理后广播）、`conversation-detail-panel.tsx`。见 [message-queue-error-recovery.md](message-queue-error-recovery.md)。同批：中断横幅右上角新增手动关闭 ×，仅本地隐藏提示（按 failed attempt id 记忆，新失败会重弹），不改暂停状态也不动队列行；冲突面 `chat/message-queue-display.tsx` + i18n×10（`dismissNotice`）。
- 2026-11-18：`paused` 下每条 PENDING 队列行新增「发送此消息并继续会话」按钮——`send_item_now` 从只接受 `open` 放宽到 `open|paused`，按 id claim 选中行（可跳过 FIFO 头），`begin_attempt` 同事务解除暂停，该行内容本身就是续跑指令；横幅关闭后按钮仍在（按原始 status 而非 `paused` 判据），续跑回合进行中不给按钮。冲突面：`acp/message_queue_drain.rs`（`send_item_now` 门槛 + 新增集成测试）、`chat/message-queue-display.tsx`、`chat/chat-input.tsx`、i18n×10（`sendNowResume`）。同批补齐上一条的后端缺口：`send_prompt_linked_full` 在写 `InProgress` 之前还有一道**重复**的 `status=="open"` 前置检查，会先于 `begin_attempt` 拒掉直发；现引入 `manual_override`（composer 直发 / 手点队列行 = true，自动 drain / 续跑 = false）并新增 `send_manual_queued_prompt`，两道门槛语义对齐，自动 drain 仍拒绝 paused。冲突面 `acp/manager.rs`、新增 `acp/message_queue_admission_tests.rs` 用例。
- `79a600219`：定时发送并入发送按钮右侧下拉，空闲时右侧分体默认隐藏、悬停浮现（触屏常显）；无 steer 通道的回合补上排队发送按钮。冲突面：`message-input.tsx`。
- `be3004562`：水母图标替换悠悠球标记，覆盖全部平台资源；轮廓由源图追踪生成（轮廓 IoU 0.993，颜色平均误差 <1/255）。删除无引用的 `app-icon.tsx`。定时发送弹窗改用轻遮罩，`DialogContent` 新增可选 `overlayClassName`，其余弹窗不受影响。冲突面：`src-tauri/icons/`（上游改动时整体冲突，重跑追踪脚本重新生成即可）、`public/icon*`、`ui/dialog.tsx`。 2026-11-15 补漏：该 commit 漏了 `src-tauri/icons/tray-icon-template.png`，macOS 菜单栏一直显示上游的括号/圆点 mark；现改由 `tray-icon-template.gen.py` 从 `icon.svg` 的水母轮廓派生单色 template（黑色 RGB + alpha，系统按菜单栏明暗自动染色，深色下即白色），不再保留独立的旧图形常量。改 `icon.svg` 后必须重跑该脚本，否则 Dock / favicon 与菜单栏会再次分叉。
- 2026-11-15 复核「升级后 macOS Dock 图标没变」：`icon.icns`（119194 B，sha256 `33e92720…`）在工作区、`be3004562`、`v0.44.0-plus.1` 三处逐字节一致；解包 `ic10` 确认是水母 + 白色高光 + 824/1024 安全区。`tauri.conf.json` 的 `bundle.icon` 含 `icons/icon.icns`，`apply-plus-identity.mjs` 不改写图标，macOS 更新走 `download_and_install` 整包替换，`relaunch.rs` 只负责重启、不设运行时 Dock 图标。结论：资源侧没有漏改，是 macOS IconServices / Dock 缓存，或 Dock 仍固定着改名前 `codeg.app`（构建期注入 `productName = YoYoCode`，产物是 `YoYoCode.app`）；用户侧处理见 `docs/releasing/v0.44.0-plus.1.md` 使用说明。为防以后真出现漏带，`.github/workflows/release.yml` 的 macOS ad-hoc 校验新增：把成品 `Contents/Resources/*.icns` 与 `src-tauri/icons/icon.icns` 做 `cmp`，不一致即失败，并打印 `CFBundleIconFile`。

### 发版校验与品牌资源（v0.44.0-plus.2）

- `.github/workflows/release.yml`：macOS ad-hoc 校验新增成品 `.app` 内 `Contents/Resources/*.icns` 与 `src-tauri/icons/icon.icns` 的逐字节比对，防止「升级后 Dock 仍是旧图标」这类漏带在 CI 里静默通过。
- `src-tauri/icons/tray-icon-template.{gen.py,png}`：菜单栏 template 改由 `icon.svg` 派生水母单色蒙版，补齐 `be3004562` 漏掉的资源；改 `icon.svg` 后需重跑该脚本。
- `public/logo/`、`scripts/jellyfish-*.gen.py`、`public/logo/animation/lottie-web-5.12.2.min.js`：高清静态 logo、两套透明呼吸动画与可复现生成脚本入库，均为 fork 自有资产，上游同步时不产生冲突面。2026-11-15 起 Lottie runtime 从 `scripts/` 移到 `public/logo/animation/`，由「关于」页按需加载（不进应用 bundle），生成自包含预览页与页面运行时共用同一份文件；`jellyfish-lottie.gen.py` 的 `LOTTIE_JS` 已同步改路径，重跑产物逐字节一致。
- 命令行改名残留（`yoyo-cli` / `yoyocode-mcp`）已收尾，但协议兼容项 `codeg-cli-hello`、`CODEG_CLI` 与历史会话中的旧 MCP server 名必须保留，属于上游同步时的固定冲突面。

### 自有文档站与上游文档链接替换（2026-11-15）

- 上游 `docs.codeg.app` 的源码不在 `spacering-net/official-website`（那是 spacering.net 公司官网，Astro + Cloudflare Worker + D1），而在 `xintaofei/codeg-docs`（VitePress，Pages CNAME 到 `xintaofei.github.io`）。已 fork 为 `ijry/yoyocode-docs`，品牌化为 YoYoCode 并发布到 `https://ijry.github.io/yoyocode-docs/`；该仓库为 fork 自有资产，不与上游同步产生冲突面。
- 本仓库内全部 `https://docs.codeg.app` 链接（14 文件 / 415 处匹配，含 10 个 README 徽章）统一替换为 `https://ijry.github.io/yoyocode-docs`，路径与锚点原样保留。冲突面：README×11、`src-tauri/src/acp/registry.rs`、`src-tauri/src/web/handlers/files.rs`、`about-settings.tsx`、`acp-agent-settings.test.tsx`；上游动这些文件时需手动合并。
- 「关于」页把「文档」按钮从上游分组移回本仓库分组（`UPSTREAM_DOCUMENTATION` → `DOCUMENTATION`），上游分组只留 `spacering-net/codeg` 仓库链接与致谢；10 语言 `openDocumentation` 恢复中性文案。
- 页面部署在 Pages 子路径，VitePress 需要 `base: '/yoyocode-docs/'`：`sitemap.hostname` 必须含 base（VitePress 不会二次补），raw HTML 里的根路径 **链接** 要手工加前缀、**public 图片** 必须保留 `/images/` 交给 Vite 补前缀（手写前缀会被当模块导入而构建失败）。
- 品牌替换会让英文自动标题 slug 从 `codeg` 变 `yoyocode`，中文文档用 `{#slug}` 固定旧名 → 必须同步 8 个 slug 及全部站内锚点，否则 `check-anchors.py` / `check-parity.py` 会失败。`codeg-server`、`CODEG_*`、`.yoyocode`（旧 `~/.codeg` 自动迁移）、`codeg://` 等技术标识保留。（`codeg://` 的保留状态已于 2026-11-22 修订，见下文「URL scheme 迁移到 yoyocode://」。）

### Web 公网访问与 MCode 配置（v0.42.0-plus.4）

- `5f70cc35c`：设置 → Web 服务集成 Tailscale Funnel。主机 CLI 检测、登录/授权、配置确认、启停恢复及自有映射清理；成功后公网 HTTPS 地址优先显示。
- `746d04dfe`：一键衔接 Web 启动、Tailscale 连接/登录和 Funnel 发布；区分设备审批、DNS 与服务未启动，取消/停止阻止后续步骤。新增 MCode v2 配置二维码，跟随当前地址并携带运行中访问令牌，供手机扫码或粘贴导入。
- 冲突面：`web/tailscale_funnel*`、`web/mod.rs` 状态共享及启停、Tauri/HTTP 注册、Web 服务设置组件、`api.ts`、国际化文件。上游同步需保留身份/映射归属、取消和地址选择逻辑。
- 验证和真实网络限制见 [tailscale-funnel-verification.md](tailscale-funnel-verification.md)，使用方式见 [tailscale-funnel.md](tailscale-funnel.md)。可在上游具备同等固定公网入口和 MCode 协议支持后评估移除。

### 会话模型切换与漫画工作台（v0.42.0-plus.4）

- `2d6f8b05a`：持久化并展示会话内模型切换；冲突面为会话事件、数据模型和前端展示，上游提供同等能力后评估合并替代。
- `6d1a591e8`：漫画工作台创作流程改进；冲突面为 `comic/` 后端与对应前端工作台，上游覆盖相同流程后评估替代。
- `86671550e`：桌面运行时窗口与托盘显示名统一，详见下节。

### 桌面窗口与托盘显示名（2026-11-10）

- 主窗口、远程工作台窗口标题、托盘悬停提示和 10 种语言的退出菜单统一使用 `YoYoCode`；保留连接名和现有菜单行为。
- 冲突面：`src-tauri/src/lib.rs`、`commands/windows.rs`、`commands/remote_workspace.rs`。这些运行时硬编码不受产品身份构建期注入覆盖，上游同步时需保留品牌差异。

### 截图窗口自动选区（2026-11-08）

- Windows 原生枚举可见顶层窗口并读取 DWM 边界，在冻结屏幕时生成按叠放顺序排列的候选选区；隐藏、最小化、cloaked、桌面与任务栏窗口被排除。
- 选区覆盖窗在尚未选定时预览悬停窗口，单击选整窗，拖拽仍为自由框选；选定后保留移动、缩放、标注、钉图、保存和复制行为。
- 冲突面：`commands/screenshot.rs` 的帧元数据与 Windows 子模块、`Cargo.toml` 的 Windows DWM feature、`lib/screenshot/` 与截图覆盖窗。该功能只支持 Windows，不放宽 macOS 捕获 API 门禁。

### macOS 截图 helper 通道（2026-11-09）

- helper 协议升级到 15，新增用户截图的 Begin/Chunk 消息；使用独立、按现有规则鉴权的短生命周期连接，不要求 Computer Use 开关或 driver 下载，也不新增 agent MCP 工具。
- 原生捕获实现仅在 macOS + computer-helper 下编译：macOS 14+ 动态加载 ScreenCaptureKit，旧系统使用 CoreGraphics 兼容路径。主程序只收图像/几何数据，保留发布脚本的捕获符号门禁。
- 显示器逻辑点和图像像素分别记录；悬停候选按实际像素换算，钉图按逻辑点定位。WebKit 复制在点击时同步发起，异步合成由 ClipboardItem 的 Promise 承接。
- 冲突面：`computer/protocol.rs`、`local.rs`、helper 分派/新原生模块、截图命令与权限入口、`copy-image.ts` 和截图覆盖窗。Mac 实机验收前不得宣称原生功能验证完成，见 `screenshot-macos-validation.md`。

### 待发送队列后端自治（2026-11-06）

- `acp/message_queue_drain.rs` + `message_queue_service.rs`：Rust 完全控制持久化队列的认领与发送，startup/30s scan + save/turn-status 触发；无页面/无连接时自行续会话建连，不再依赖前端 effect。
- 新 migration `m20261106_000001_message_queue_delivery`，原子 claim/发送确认、陈旧保存防复活；sending 交付不确定时保留 uncertain 并要求确认后 retry，不宣称 exactly-once。
- desktop/web 与 mcode-app 用 `message_queue_capabilities` fail-closed 门控；失败显示和确认重试，保留旧宿主兼容。
- 冲突面：ACP manager/lifecycle、双 runtime bootstrap、队列 handlers/types、前端 queue hook/panel/display。详细协议与原生复制见 [backend-message-queue-drain.md](backend-message-queue-drain.md)。

- 会话执行错误暂停/原上下文继续：`message_queue_state/attempt` 持久化恢复gate，实际轮次success才释放后续，UI空队列也有固定继续提示，CAS防多端重复点击。见 [message-queue-error-recovery.md](message-queue-error-recovery.md)。

- 一次性定时发送：`scheduled_at` 列 + `message_queue_enqueue/set_schedule/remove` 原子 patch API + capabilities `scheduled_send`；claim 头跳过未到期项（未来定时不挡普通消息），drainer 按最近 deadline 唤醒；旧 full-save 不触碰时间、漏列不删定时行、显式删除走 REMOVED 墓碑。desktop/Web/App 弹窗（30 分钟/2 小时预设）与行内转换。

### CI 发布

- **tag 规则（强制）**：`v<app version>-plus.N`，如 `v0.41.3-plus.1`。不带
  `-plus.N` 后缀的 tag 会在 CI 直接失败 —— 那意味着产物要带着官方身份出仓库。
  `-plus.N` 传给身份注入脚本；`-plus` 前缀部分必须精确等于 `tauri.conf.json`
  的 `version`（safe 模式下与上游一致）。
- **产物**：Windows NSIS 安装包 + Linux deb/appimage + macOS app（固定自签）+
  server 二进制 + updater 工件与 `latest.json`（PLUS 私钥签名）+
  `ghcr.io/ijry/YoYoCode:<version>` 镜像。不推 Docker Hub（无 secret）。
- **macOS 走固定自签 Code Signing**：无 Developer ID 证书。GitHub `release`
  环境里的 `YOYOCODE_MACOS_SIGNING_P12_BASE64`、`YOYOCODE_MACOS_SIGNING_P12_PASSWORD`
  （Secrets）和 `YOYOCODE_MACOS_SIGNING_IDENTITY`（Variable）被 CI 导入临时
  keychain。`prepare-sidecars.mjs` 先以 ad-hoc 封好 helper，随后 release.yml 用
  同一张长期自签证书重签 `yoyocode-computer-helper.app`，并让 Tauri 以
  `APPLE_SIGNING_IDENTITY` 覆盖本地默认的 `signingIdentity = "-"`、重签主程序。
  这样 helper 的 TCC designated requirement 绑定到 identifier + 固定证书，而不是
  每次构建都会变化的 cdhash。自签证书没有 Apple Team ID，`YOYOCODE_COMPUTER_*`
  信任锚与 Apple 公证仍不启用（helper 走 development peer 分支）；CI 校验
  Authority、Bundle ID 且 designated requirement 不含 `cdhash H`，最后在
  `always()` 步骤删除临时 keychain 与 P12。server 二进制仍不发布 macOS 版，
  macOS 用户走桌面版。

## PLUS 产品身份（release-identity）

**新增** `scripts/apply-plus-identity.mjs` —— 构建期改写产品身份，**不提交字段
改动本身**：

| 字段 | 上游 | PLUS |
| --- | --- | --- |
| `productName` | `codeg` | `YoYoCode` |
| `identifier` | `app.codeg` | `net.lingyun.yoyocode` |
| `plugins.updater.endpoints` | 上游 releases | PLUS releases 的 `latest.json` |
| `plugins.updater.pubkey` | 上游的 minisign 公钥 | PLUS 自己的 minisign 公钥 |
| `bundle.createUpdaterArtifacts` | `true` | `true`（用 PLUS 私钥签名） |
| `bundle.macOS.signingIdentity` | 未设置（上游走 env） | `"-"`（本地默认；CI 用 `APPLE_SIGNING_IDENTITY` 覆盖为固定自签） |
| `version` | `x.y.z` | `x.y.z-plus.N`（见「版本模式」） |

为什么用构建期注入而不是 patch 提交：`version` 上游每次发版都会动，一旦在分支里
patch 它，每次同步必冲突且 rerere 帮不上（值每次都不同）。注入之后 git 历史里这些
字段和上游逐位相同 —— 永久冲突面归零。

### 为什么必须换 identifier

Tauri 的 `app_data_dir()` 直接从 `identifier` 推导，换掉它就等于换掉整个数据目录：
`…/net.lingyun.yoyocode/` vs `…/app.codeg/`。

Rust 里凡是硬编码数据目录名的地方统一走 `paths::BUNDLE_IDENTIFIER`
（`net.lingyun.yoyocode`）；`paths::LEGACY_BUNDLE_IDENTIFIER`（`app.codeg`）只作只读
回退，让 CLI / helper 仍能找到上游版或旧构建写的数据。`tauri.conf.json` 的基线
identifier 与测试专用 identifier 保持 `app.codeg` 不动（helper 的签名 id 已于 2026-12-28 改为 `net.lingyun.yoyocode.computer-helper`，见下文）。

### 为什么必须换掉 updater 的源与公钥

不换的话，PLUS 装到用户机器上会自动更新成官方版：plus 功能全丢，且 PLUS 写入的库
官方版读不了（`backup/core.rs` 的 `evaluate_compat` 会因未知 migration 拒绝）。
沿用上游公钥也不行 —— 我们没有对应私钥，签不出能通过验证的更新包。

现在源指向 `ijry/YoYoCode` 的 release（`latest.json`），公钥换成 PLUS 自己的
minisign 密钥对：

- 私钥：`D:\Repos\xyito\config\codeg-plus\codeg-plus.key`（base64 单行，口令为空），
  同时配在 fork 的 `TAURI_SIGNING_PRIVATE_KEY` / `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
  两个 secret 上
- 8 月的旧密钥已归档为 `codeg-plus.key.legacy-2D14EC03`（公钥从未发布过，直接
  轮换无损失）
- 私钥丢失 = updater 报废；换钥必须同步改 `scripts/apply-plus-identity.mjs` 并发新版

### 版本模式

- **`semver`（默认）**：`tauri.conf.json` 的 `version` 写成 `x.y.z-plus.N`，桌面端
  编译进去的当前版本与 `latest.json` 都带迭代号，`plus.4 → plus.5` 才能被 updater
  识别为更新。
- **`safe`（逃生舱）**：`version` 保持纯三段 `x.y.z`（上游原样），`--version-mode
  safe` 启用；仅在 semver 打包真出问题时临时回退，代价是桌面端重新失去迭代号比较能力。

为什么从 safe 切到 semver（2026-11-17）：桌面端 `tauri-plugin-updater` 的默认比较是
`release.version > current_version`，而 semver 里 `0.44.0-plus.N < 0.44.0`。safe 模式
下迭代号只活在 tag 里、从不进 version，于是 latest.json 与本机版本恒为同一个纯三段号，
桌面端永远报告「已是最新」—— plus.1 到 plus.4 的桌面用户一次都没收到过更新提示。
把迭代号写进 version 后，两端同带 plus.N，排序由 semver 正确处理（`update/version.rs`
的 `plus_iterations_are_ordered_numerically` 测试覆盖）。

原先把 semver 留作可选、默认 safe 的理由是 Windows MSI 的 ProductVersion 不接受
prerelease 段；但 MSI 早因 tauri#14681 在 `release.yml` 跳过（Windows 只打 NSIS +
updater），这条顾虑随之消失。

**存量用户的一次性断裂**：plus.1 ~ plus.4 装到机器上的都是纯三段 `0.44.0`。按 semver，
新版 `0.44.0-plus.N` 反而比它「小」，这些用户仍收不到自动更新，需手动装一次首个
semver 版（从那一版起后续迭代恢复自动检测）。与 plus.1 / plus.2 因 server 改名需
手动重装是同类的一次性迁移成本。

### 禁止修改（跨版本互操作契约）

以下两处一旦在 PLUS 侧改动，官方版与 PLUS 之间的备份导入导出就会失效：

- `commands/backup/manifest.rs` 的 `BACKUP_KIND`、`BACKUP_FORMAT_VERSION`
- `core.rs` 的 `is_excluded_upload()` 里 `.codeg` 前缀判定 —— 改前缀会让 restore
  的安全快照被打进备份，套娃

归档内的 DB 路径已于 2026-12-03 从 `db/codeg.db` 改为 `db/yoyocode.db`
（`backup/{core,archive,restore}.rs` 三处一致），因此**与官方 Codeg 的备份互导不再
可用** —— 这是有意接受的代价。`restore.rs` 的 `LEGACY_DB_STAGING_NAME` 与
`archive::validate_manifest` 仍认老路径，老 PLUS 备份照常导入，staging 阶段归一到
新名。

### 数据迁移：官方版 → PLUS

manifest 里没有任何 identifier / app 身份字段，兼容门禁只有两条
（`commands/backup/core.rs` 的 `evaluate_compat`）：

- `format_version > BACKUP_FORMAT_VERSION || kind != BACKUP_KIND` → 拒
- `!known_migration(&manifest.latest_migration)` → 拒（"备份比本程序新"）

判据是"这个 migration 名我认不认识"，不是版本比大小。于是：

| 方向 | 结果 |
| --- | --- |
| 官方 → PLUS | ✅ 通。PLUS 建立在上游之上，migration 是超集 |
| PLUS → 官方 | ❌ 干净拒绝（"备份比本程序新"），不会写坏数据 |

单向可导，符合数据隔离的预期。

## 向上游贡献（参考 PR #1062 的路径）

1. `git switch -c feat/xxx upstream/main`——从纯上游起点开分支，绝不能基于 main
   （否则 PR 会把其他本地补丁一起拖进去）
2. `git cherry-pick <main 上的本地 commit>`（或按 PR 范围重写）
3. push 到自己的 fork、向上游发 PR；上游合并后该内容与本地一致，merge 不再
   冲突，在上表把它标记为"已上游"

### server 二进制与 Release 资产全量改名（2026-11-15）

- 承接「连二进制一起改名」：`codeg-server` 全量统一为 `yoyocode-server`。Cargo `[[bin]]` 名与 `src/bin/codeg_server.rs` → `yoyocode_server.rs`、压缩包内可执行文件名、Release 资产名、安装目录名、Docker / PATH 命令名、更新器查找名、i18n 文案、文档与测试夹具全部同步；下划线形式 `codeg_server` 的注释引用一并更新。
- `.github/workflows/release.yml` 删除 matrix `legacy_artifact` 与双份复制 / 签名 / 上传循环，每个平台只产一套 `yoyocode-server-*` 资产；`install.sh` / `install.ps1` 删除「新名 404 回退旧名」逻辑；`scripts/server-release.test.mjs`、`scripts/server-install-download.test.mjs` 断言同步改为单资产 / 不重试。
- **保留**：`CODEG_*` 环境变量、`CODEG_STATIC_DIR`、`.yoyocode` 数据目录（旧 `~/.codeg` 自动迁移）、`codeg://` URL scheme、桌面端安装包文件名前缀等协议与兼容标识（`codeg://` 的保留状态已于 2026-11-22 修订，见下文「URL scheme 迁移到 yoyocode://」）；`.workbuddy/memory/`、`.zcode/plans/`、`docs/releasing/v*.md`、`docs/model-switch-history.md` 等历史归档保留原文，避免篡改历史记录。
- **升级风险**：plus.1 / plus.2 已发布的内置更新器会在新包内查找旧名 `codeg-server`，从这些版本直接走「软件更新」到下一版会失败，需手动重装或由发版时额外提供兼容副本。旧 Release 中已存在的 `codeg-server-*` 资产是否删除、是否发 plus.3 另行决定。
- 上游同步冲突面进一步扩大：Cargo.toml、release.yml、两份 install 脚本、Dockerfile*、AGENTS.md / CLAUDE.md、README×11、docs/cli.md 等均属 fork 自有改动，上游动这些文件时需手动合并。

### 发版 v0.44.0-plus.3（2026-11-15）

- 第三个 PLUS 迭代，覆盖自 `v0.44.0-plus.2` 以来的 10 个提交。Release 说明见 `docs/releasing/v0.44.0-plus.3.md`；`create-draft-release` 直接取 tag 指向 commit 的 message 当 Release body，所以 `chore(release)` 提交正文必须承载完整说明。
- 本版把前面几节的改动正式交付：关于页三分组与动态 Lottie 水母徽标、自有文档站与 415 处链接替换、文档站 MCode 自有化，以及 `codeg-server` → `yoyocode-server` 全量改名与单套 Release 资产。
- **升级断裂（已知限制，已写入 Release 说明）**：plus.1 / plus.2 的内置更新器会在下载包内查找旧名 `codeg-server`，本版包内只有新名，从旧版直接走应用内更新会失败，需手动重装；本版之后恢复正常。
- 已发布 Release 里的旧 `codeg-server-*` 资产本版未删除，保留历史安装兼容；是否清理另行决定。
- 版本仍为 safe 模式：`tauri.conf.json` / `package.json` 保持 `0.44.0`，迭代号由 tag 与 Release 标题承载，server Cargo 版本由 `--iteration 3` 注入为 `0.44.0-plus.3`。

### ZCode 供应商切换（v0.44.0-plus.4）

- `src-tauri/src/commands/zcode_provider.rs`（fork 自有新文件）：`acp_zcode_list_providers` 双模式命令，镜像上游 zcode-acp 桥接的供应商扫描（`~/.zcode/v2/config.json` 供应商表 + `acp-accounts.json` 叠加 + `providerSelectable` 可用性判定），只出 id / 名称 / 可用性、永不携带密钥；`ZCODE_HOME`（agent env 优先）跟随。接线：`commands/mod.rs`、`lib.rs` invoke_handler、`web/handlers/acp.rs`、`web/router.rs`。
- `commands/acp.rs`：`agent_env_keys` 为 ZCode 加显式条目（占位符 `ZCODE_ACP_BASE_URL` / `ZCODE_ACP_API_KEY` 特意避开 `ZCODE_BASE_URL` —— 它是 app-server 的 service origin，桥接器会剥离继承值；模型槽 `ZCODE_MODEL` 是真实变量）；`keeps_own_providers` 收编 ZCode，绑定模型供应商直接拒绝。
- 前端：`acp-agent-settings.tsx` 的 ZCode 面板新增供应商下拉（写 `env_json` 的 `ZCODE_PROVIDER`，与 env 文本框同一 Save 提交；手输自定义 id 透传，未启用项带提示）；`lib/{api,types}.ts`、i18n×10、`acp-agent-settings.zcode.test.tsx`（4 用例）。
- 上游跟进：供应商元数据 / 会话级切换 / 账号套餐可见性已提 william0wang/zcode-acp#400；上游落地后可把「下拉 + 新会话生效」升级为会话内切换。上游动 `commands/{acp,mod}.rs`、`lib.rs`、`web/{router,handlers/acp}.rs`、`acp-agent-settings.tsx`、i18n 时需手动合并。

### ZCode 供应商实时切换（上游 #400 已落地）

- `src-tauri/src/acp/registry.rs`：内置 zcode-acp 桥接 pin `0.85.2` → `0.88.1` —— 0.88.0 起桥接在 model 选项上提供 `_meta.zcode`，0.88.1 修 #404（切换前按 registry snapshot 解析 model ref），并补 0.85.3→0.88.1 的逐版本评审注释。
- `acp/types.rs` + `acp/connection.rs`：`SessionConfigOptionInfo` 新增 `zcode`（`ZcodeProviderMeta`，含 `providers[]` 与 `current_provider_id`）。SDK 本就保留 `_meta`，这里**只提取 `zcode` 键**、不透传其它 agent 的私有 `_meta`；畸形或部分载荷降级为 `None`，不让元数据成为解析门禁。session/new、load、resume、fork 与每次 `config_option_update` 共用同一条映射，故列表随凭证变更实时刷新。
- 前端：`buildSessionSettings` 在 model 选项带 `_meta.zcode` 时额外产出一个 `target = config:model` 的供应商选择项 —— 选中就是一次普通 model 切换（值为 `providerId\defaultModel`），**无需重连**；`current_provider_id` 直接来自桥接，取代原先「不知道桥接默认选谁」的黑盒。这条是唯一来源：`use-zcode-provider-setting.ts`、`zcodeProviderSetting()` 与 `SessionSettingTarget` 里的 `zcode-provider` 分支连同其文案键一并删除，不再保留旧桥接的「磁盘扫描 + `ZCODE_PROVIDER` 钉住」回退（见下方不兼容说明）。
- `mcode-app`：`types/acp.ts` 同步 `zcode` 契约；`services/remoteSettings.ts` 新增 `zcodeProviderChoices()`，把元数据摊平成可渲染项（含不可用原因与 `switchValue`），同时删掉随之失去调用方的 `listRemoteZcodeProviders()`、`zcodePinnedProvider()`、`withZcodePinnedProvider()`、`ZCODE_PROVIDER_AUTO` 与 `ZcodeProviderOption`。其 `normalizeSessionConfigOptions` 是透传式的，数据不会丢。输入框的「供应商」页签改为单一来源：点选即 `acp_set_config_option(model, providerId\defaultModel)`（免重连、免写远端 agent env），勾选取 `current_provider_id`；`_meta` 缺失时该页签不出现，「自动」行与重连路径一并移除。
- 文档：`docs/agents/zcode.md` 的 pin 版本由过期的 `0.82.0` 更正为 `0.88.1`，并补上供应商选择器的行为说明。
- 不兼容说明（有意为之，不做降级）：供应商选择器只认 `_meta.zcode`。桥接 < 0.88.0（内置 registry 已 pin 0.88.1；仅自建/自定义 agent 才可能指向旧版）不显示该选择器，也没有磁盘扫描兜底；需要连接前钉供应商时，在 agent 的 env 里显式设 `ZCODE_PROVIDER`（设置页仍然支持）。`session/new` 响应**顶层**的 `_meta.zcode`（启动快照）也未取 —— model 选项上的那份在同一响应里就有，取两份只会多一条需要对齐的状态。
- 验证边界：桌面与 server-bin 两端 `cargo check`、前端 `tsc --noEmit` + vitest、mcode-app 服务层 jest 均通过；`mcode-app` 的 `.uvue` 不在任何 tsc/jest 覆盖面内（需 HBuilderX 编译），该页签改动为静态复核（esbuild 语法校验）+ 逻辑对齐既有 `selectDetailConfigValue` 通道，未做真机验证。

### URL scheme 迁移到 yoyocode://（2026-11-22）

- 修订此前「`codeg://` 保留」的决策：OS 深链注册从 `codeg` 改为 `yoyocode`（`tauri.conf.json` 的
  `plugins.deep-link.desktop.schemes` 是唯一声明源，macOS plist / Windows NSIS / Linux desktop 全部跟随），
  **不再注册 `codeg://`** —— PLUS 与上游官方 Codeg 不再抢同一个 scheme（后者后装者也赢，之前是谁后装谁赢）。
- **解析层双认**：新写入统一 `yoyocode://`（Rust `url_scheme::SCHEME` / 前端 `REFERENCE_SCHEME`），
  存量 DB 消息、磁盘会话文件、旧草稿、LLM 上下文里的 `codeg://` 依旧解析渲染路由
  （Rust `strip_scheme_prefix` + `SCHEME_ALT` 正则；前端 `reference-uri.ts` 的 `SCHEME_ALT` 正则 + 双 embedded 前缀）。
  不迁移存量数据。`docs/url-scheme.md` 的「Legacy `codeg://` links」一节记录了后果：外部脚本/浏览器里的
  旧 `codeg://` 深链从此不再唤起本 app。
- 落点：Rust `deep_link.rs` / `agent_mentions.rs`（解析）、`cli_run/wire.rs` `session_link()`、
  `cli/commands.rs` `open`、`delegation/tool_schema.json` + `companion.rs` + `assistants.rs`（子智能体可见格式）；前端
  `reference-uri.ts` 五个解析正则与 `EMBEDDED_URI_PREFIX`、`suggestion/adapters.ts` 四个模板串、
  `rehype-allow-codeg.ts` sanitize 白名单（`codeg` 与 `yoyocode` 都放行）、markdown 链接/adapter/粘贴白名单等散落前缀判断、
  `attachment-files.ts` 引用去重改 scheme 无关比较。
- 依旧**保留**：`CODEG_*` 环境变量、`.yoyocode` 数据目录（旧 `~/.codeg` 自动迁移）、产品名命名
  （`parseCodegReferenceUri`、`rehype-allow-codeg.ts` 文件名、CSS 类、`codeg:*` 存储 key）等兼容标识；
  历史归档原文不动。

### 同步 codeg v0.49.0（2026-11-28）

- 合并 `upstream/main` 至 `20e5e2774`（含 v0.49.0 及其后续修复），保留
  YoYoCode 产品身份、漫画工作台、后端消息队列、定时发送、手动暂停、
  轮次上限续跑、模型切换记录和账号配额。
- 上游个人助手和消息回退编辑与本地队列共用发送入口：编辑期间维持发送
  屏障，自动发送不解除错误暂停；取消命令仍区分用户操作和内部取消，
  同时保留上游显式停止子任务的处理。
- 漫剧工作台通过 `workbench-task-handoff` 将任务送入当前会话的消息队列，
  延续当前上下文；按标签、项目和智能体匹配，关闭标签时清理。该模块从旧的
  `ask-selection-handoff` 整理而来，与上游询问侧栏各自独立；快捷菜单使用同一漫画入口。
- 新助手引用兼容 `yoyocode://bot/` 和旧 `codeg://bot/`；MCP 工具审批与
  配置保留名兼容 `yoyocode-mcp` 和旧名称。
- 新版最近会话使用上游时间分组与独立分页；其他列表保留本地每页 5 条。

### 会话列表轻量预览（v0.50.1-plus.3）

- 宿主统一事件入口将主线程助手文本投影为每会话 128 字符尾部；新增 web/conversation_previews.rs、web/preview_projection.rs 和 conversation_preview 独立表迁移。预览不更新会话排序时间，不采集思考/子代理/工具原始输出。
- 既有鉴权 WS 新增 subscribe_previews / unsubscribe_previews 和 previews 快照、增量帧；按 socket 每 300ms 合并推送，只向明确订阅者发送，不建立列表完整 attach。结束持久化，缓存有界。
- 配套 mcode 使用批量 scope 和行级缓存，左上角视图菜单复用默认关闭的偏好；本版只发布宿主。合并上游 event_bridge、web/ws、数据库迁移或启动代码时保留投影接线和作用域生命周期。


### 会话列表语义活动流（v0.50.1-plus.4）

- `f68c8b7b2`：在既有轻量预览上加入接口提供的思考、工具、子智能体与后台执行活动；新增 web/preview_activity.rs，有界语义缓存和父子投影不依赖详情 attach，不发送工具原始载荷。
- 推送合并从 300ms 调为 100ms；stream_id / offset / active 支持精确增量字幕及停止静态保留。迟到分片/通知和未知任务增量遵循 SessionState 生命周期，不制造幽灵活跃轮次。
- 仅新增 conversation_preview.kind 字段迁移，保留已发布迁移，仍不更新会话排序时间；落库与网络频率分离。同步上游 ACP 事件、数据库迁移或预览投影时保留这些接线及语义边界。
- 配套 mcode 的流式字幕仍为默认关闭的可选能力；本次仅发布宿主。发布说明和实际测试限制见 docs/releasing/v0.50.1-plus.4.md，版本基线保持 0.50.1，由发布流水线注入 plus.4。

### 轮次上限恢复与断流自动继续（v0.50.2-plus.1）

- 9d5bde9ca：轮次上限恢复的 compact 模式不再回退到新会话（压缩命令缺失或压缩失败时改为在老会话排队并广播降级原因）；发送 /compact 前复核队列闸门，让用户点过的「继续」优先；配置同步 apply 后刷新运行时配置，使跨设备同步的恢复模式无需重启。
- 1d4c8c10：按 stream disconnected before completion 前缀识别 Codex 断流，自动在原会话队列首位放置继续项；连续失败计数（默认开启/最多 3 次，可配 1–10），成功回合清零，上限时广播 max_retries_reached。新增「错误处理」设置 Tab，迁入原轮次上限配置并新增断流设置，i18n×10。
- 冲突面：cp/service_error.rs、cp/turn_limit_continuation.rs、commands/turn_limit_continuation.rs、web/{event_bridge,router,handlers/turn_limit_continuation}.rs、commands/config_sync/portable_keys.rs、lib.rs、components/settings/{settings-shell,general-settings,turn-limit-continuation-settings,stream-disconnect-settings}.tsx、pp/settings/error-handling/、lib/{api,types}.ts、i18n/messages/×10。合并上游 ACP 事件/连接错误路径、设置导航或 i18n 时保留这些接线。
- 发布说明与验证限制见 docs/releasing/v0.50.2-plus.1.md；版本基线保持 0.50.2，由发布流水线注入 plus.1。
### 发行格式修正（v0.50.2-plus.2）

- a484db25：general-settings.tsx 删除迁移后多余空行、settings-shell.tsx 补回对象分隔换行；仅 Prettier 格式修正，无行为变化。发布说明见 docs/releasing/v0.50.2-plus.2.md。
### 断流自动继续真正发出（v0.50.2-plus.4）

- 89307e8c2：断流恢复排队后自动 equest_continue 恢复暂停队列并广播 message-queue://state；handle_turn_notification 补上对 update meta 中 AIR sessionFailure 的 	ry_send_for_failures 调用；恢复前等待回合结算。冲突面：cp/{connection,turn_limit_continuation}.rs。发布说明见 docs/releasing/v0.50.2-plus.4.md。

### 遗留命名清理与升级迁移（2026-12-03）

- 运行时 DB 文件名 `codeg.db` / `codeg-dev.db` → `yoyocode.db` / `yoyocode-dev.db`
  （`db/mod.rs::database_file_name()`），所有 `*.lock` 派生名自动跟随。
- 一次性启动迁移 `db/mod.rs::migrate_legacy_database()`：在 restore 与连接之前，
  新名不存在且老名存在时原子重命名 DB + `-wal` + `-shm`；新名已存在则跳过，幂等。
  老的 `*.lock` 文件不删（空锁文件，留着无害）。
- 备份归档内 DB 路径改为 `db/yoyocode.db`，老 `db/codeg.db` 仍可导入
  （`restore.rs::normalize_staged_db_name()` + `archive::validate_manifest` 双认）。
- 硬编码数据目录名统一走 `paths::{BUNDLE_IDENTIFIER, LEGACY_BUNDLE_IDENTIFIER}`；
  `app.codeg` 保留为只读回退。helper 签名 id / plist 已随 2026-12-28 的 helper 改名更新，
  基线 identifier 与测试专用 identifier 不动。
- 冲突面：`db/mod.rs`、`commands/backup/{core,source,archive,restore}.rs`、
  `srn/web/tests.rs`、`paths.rs`、`git_credential.rs`、`acp/{binary_cache,connection}.rs`、
  `cli/connect.rs`、`computer/{agent,local,targets}.rs`、`computer/helper/driver_proc.rs`、
  `cli_run/shim.rs`、`lib.rs`、`docs/{cli,srn-web-sign-in,PLUS-PATCHES}.md`。

### 环境变量 YOYOCODE_HOME（2026-12-03）

- `CODEG_HOME` → `YOYOCODE_HOME`：`paths::home_override()` 单点读取，优先新名，非空 `CODEG_HOME` 作 legacy 回退，老部署的显式 home 覆盖不失效。
- 生产读取点（paths.rs 各 `*_root()`、`acp/binary_cache`、lib.rs / yoyocode_server.rs 的分裂警告）统一走 helper；默认值改为 `~/.yoyocode`，老 `~/.codeg` 在启动时自动迁移过去（见下节）。
- 测试夹具改用新变量，`CODEG_HOME` 只剩 helper 回退分支与显式清除两处；新增新名优先 / 旧名回退的单测。
- 其他 `CODEG_*`（`CODEG_DATA_DIR` / `CODEG_PORT` / `CODEG_CLI` 等）不变；`forge/deliver.rs` 的同名常量是上游 URL，不是环境变量。
- 冲突面：`paths.rs`、`acp/{binary_cache,connection,minimax_code}.rs`、`commands/{acp,logging,mcp}.rs`、`computer/local.rs`、`browser/shim/linux_child_tests.rs`、`lib.rs`、`bin/yoyocode_server.rs`、`tests/log_file_budget.rs`。

### 默认主目录改为 ~/.yoyocode（2026-12-03）

- `paths::CODEG_DIR_NAME`（`.codeg`）→ `YOYOCODE_DIR_NAME`（`.yoyocode`），`LEGACY_CODEG_DIR_NAME` 保留。`migrate_legacy_home_dir()` 在两个二进制启动最早期把老 `~/.codeg` 整体 rename 到 `~/.yoyocode`（显式 home override 时跳过，新目录已存在时幂等，Windows 文件占用导致迁移失败则保留老目录并告警）。`codeg_home_dir()` 的回退只在迁移失败时兜底。
- **隔离效果**：迁移后 YoYoCode 与上游 Codeg 不再共享 `~/.codeg` 里的 skills / pets / preferences；代价是官方版会找不到这些用户数据。桌面 `run()` 在读取 `preferences.json` 之前、server `main()` 在 `ensure_user_npm_prefix_in_path()` 之前调用，避免读到迁移前的路径。
- 9 个 `codeg_*_root()` 的 fallback 统一走 `codeg_home_dir()`，不再各自拼 home；`preferences.rs` 也改走同一入口。
- 刻意不跟随 `YOYOCODE_HOME` / 数据目录的跨实例共享路径（`mcp_engine/agents.rs::real_codeg_dir()`、`process.rs::user_npm_prefix()`）同样做新名优先 + 老目录回退。
- 备份系统里的 `.codeg-*` 前缀（临时目录/快照/manifest）是跨版本契约，保持不动；历史发布文档原文不动。
- 冲突面：`paths.rs`、`preferences.rs`、`process.rs`、`commands/mcp_engine/agents.rs` 及约 50 处注释/测试夹具；上游同步时保留品牌差异。


### macOS 电脑操作 helper 前缀改为 yoyocode（2026-12-28）

- 将电脑操作 / 录屏权限 helper 的用户可见名称与签名身份统一到 `yoyocode`：可执行文件 `codeg-computer-helper` → `yoyocode-computer-helper`（Windows 为 `.exe`），macOS app `codeg-computer-helper.app` → `yoyocode-computer-helper.app`，`CFBundleName` / `CFBundleDisplayName` 同步更新，`CFBundleIdentifier` 与签名标识 `app.codeg.computer-helper` → `net.lingyun.yoyocode.computer-helper`。
- 构建/发布链路同步：`prepare-sidecars.mjs`、`build.rs`、`tauri.conf.json`、`tauri.macos.conf.json`、`macos/yoyocode-computer-helper.plist`、`release.yml`、安装脚本、NSIS 钩子、更新器测试与 `server-release.test.mjs`。Cargo 包名仍为 `codeg-computer-helper`（与 `codeg-mcp` / `codeg-cli` 的包名约定一致），仅 `[[bin]]` 改名。
- **实现注意**：`HELPER_SIGNING_ID` 是 `CFBundleIdentifier`（`net.lingyun.yoyocode.computer-helper`），同时也是 `launch_req::signed_by` 的 `signing-identifier`；不要把 `HELPER_SIGNING_ID` 改成可执行文件名 `yoyocode-computer-helper`（上游 `signed_by` 的测试向量用裸 `identifier` 只是测试夹具，真实签名身份来自 Info.plist 的 bundle identifier）。
- 运行时错误、系统设置文案（i18n×10）、设置页注释和截图权限说明全部改为 `yoyocode-computer-helper`；启动校验、Info.plist、sidecar 暂存与发布门禁互相断言新名称。
- **升级影响**：macOS TCC 授权按 helper 的签名身份记录，旧版 `codeg-computer-helper` 的屏幕录制 / 辅助功能授权不会自动继承；升级后需在系统设置中为 `yoyocode-computer-helper` 重新授权（旧条目可手动移除）。从旧 ad-hoc 包切到固定自签证书的第一次更新也需重新授权一次；之后只要证书、私钥与 Bundle ID 不变，主程序/helper 更新时 cdhash 可变化而 TCC 授权保持。

### macOS 固定自签 Code Signing（2026-12-28）

- 参考 OTools 的 `config/otools` 固定签名方案，在私有配置目录生成并保留一套 YoYoCode 专用长寿命材料：RSA 3072、SHA-256、10 年有效期、`CA:FALSE`、`digitalSignature`、`codeSigning` EKU 的自签证书及加密 P12（含私钥），私钥不进入 YoYoCode 仓。
- GitHub `ijry/YoYoCode` 新建 `release` 环境；`build-tauri` 使用该环境。环境内写入 Secrets `YOYOCODE_MACOS_SIGNING_P12_BASE64`、`YOYOCODE_MACOS_SIGNING_P12_PASSWORD` 与 Variable `YOYOCODE_MACOS_SIGNING_IDENTITY=YoYoCode macOS Code Signing`。
- `.github/workflows/release.yml` 的 macOS job 把 P12 导入临时 keychain，重签 `yoyocode-computer-helper.app`（显式 `--identifier net.lingyun.yoyocode.computer-helper`），并以 `APPLE_SIGNING_IDENTITY` 覆盖 Tauri 的 `signingIdentity` 重签主程序；门禁检查 `Authority`、Bundle ID 及 designated requirement 不含 `cdhash H`，`always()` 步骤恢复原 keychain 列表并删除临时 keychain/P12。
- 行为边界：自签证书不是 Apple Developer ID，不能通过 Gatekeeper/公证信任；它只稳定本机 TCC 身份。旧 ad-hoc 包的授权在首次切换到自签包时仍会重来一次，此后同一证书签名的更新保留授权。更换/丢失证书或私钥、或修改 Bundle ID，都会失去旧授权。

### 电脑操作环境变量统一为 YOYOCODE_COMPUTER_*（2026-12-28）

- 将上游遗留的 `CODEG_COMPUTER_*` 全部统一为 `YOYOCODE_COMPUTER_*`：`YOYOCODE_COMPUTER_USE`（服务器运行时开关）、`YOYOCODE_COMPUTER_SOURCE`（Cargo build script 自动编译进主程序与 helper 的源码指纹）、`YOYOCODE_COMPUTER_PEER_REQUIREMENT` / `YOYOCODE_COMPUTER_HELPER_REQUIREMENT` / `YOYOCODE_COMPUTER_TEAM_ID`（macOS 签名信任锚）以及调试用的 `YOYOCODE_COMPUTER_HELPER_BIN`。
- `yoyocode-server` 的运行时开关只读取 `YOYOCODE_COMPUTER_USE`，**不保留** `CODEG_COMPUTER_USE` 兼容回退；旧部署需要更新环境变量。API 错误文案、安装脚本注释、Rust/TypeScript 注释与测试同步更新。
- 同步面：`.github/workflows/release.yml`、`src-tauri/build_support/helper_fingerprint.rs`、`apps/codeg-computer-helper`、`crates/codeg-acp`、根包 server/handler/tests 与前端 computer API 注释。实现测试明确断言旧变量被忽略、新变量生效。
