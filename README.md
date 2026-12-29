<h1 align="center">
  <a href="https://ijry.github.io/yoyocode-docs"><img src="./public/icon.svg" alt="YoYoCode logo" width="64" align="absmiddle" /></a> YoYoCode
</h1>

<p align="center">
  <a href="https://github.com/ijry/YoYoCode"><img src="https://img.shields.io/github/stars/ijry/YoYoCode?style=flat&color=e91e63" alt="GitHub stars" /></a>
  <a href="https://github.com/ijry/YoYoCode/releases/latest"><img src="https://img.shields.io/github/v/release/ijry/YoYoCode?style=flat&color=e91e63" alt="Latest release" /></a>
  <a href="https://github.com/ijry/YoYoCode/releases"><img src="https://img.shields.io/github/downloads/ijry/YoYoCode/total?style=flat&color=e91e63" alt="Total downloads" /></a>
  <a href="./LICENSE"><img src="https://img.shields.io/github/license/ijry/YoYoCode?style=flat&color=e91e63" alt="License" /></a>
  <a href="https://ijry.github.io/yoyocode-docs"><img src="https://img.shields.io/badge/docs-yoyocode--docs-3451b2?style=flat" alt="Documentation" /></a>
  <a href="https://ijry.github.io/yoyocode-docs/zh/getting-started/installation"><img src="https://img.shields.io/badge/macOS%20%7C%20Windows%20%7C%20Linux%20%7C%20Docker%20%7C%20iOS%20%7C%20Android-03a9f4?style=flat" alt="Platforms: macOS, Windows, Linux, Docker, iOS, Android" /></a>
</p>

<p align="center">
  <sub><a href="./docs/readme/README.en.md">English</a> · <strong>简体中文</strong> · <a href="./docs/readme/README.zh-TW.md">繁體中文</a> · <a href="./docs/readme/README.ja.md">日本語</a> · <a href="./docs/readme/README.ko.md">한국어</a> · <a href="./docs/readme/README.es.md">Español</a> · <a href="./docs/readme/README.de.md">Deutsch</a> · <a href="./docs/readme/README.fr.md">Français</a> · <a href="./docs/readme/README.pt.md">Português</a> · <a href="./docs/readme/README.ar.md">العربية</a></sub>
</p>

<p align="center">
  <strong>多智能体编码工作台。</strong><br/>
  把所有 AI 编码智能体收进同一个地方 —— 并让它们协同工作。
</p>

<h3 align="center"><a href="https://github.com/ijry/YoYoCode/releases/latest"><ins>下载 YoYoCode</ins></a> · <a href="https://ijry.github.io/yoyocode-docs/zh"><ins>使用文档</ins></a> · <a href="https://getmcode.lingyun.net"><ins>App · getmcode.lingyun.net</ins></a></h3>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./docs/images/workspace-dark.png" />
    <img src="./docs/images/workspace-light.png" alt="YoYoCode 工作区：与智能体的对话、实时 diff 与项目文件并排呈现" width="960" />
  </picture>
</p>

<table>
  <tr>
    <td width="50%" valign="top">🧩 <strong>一个界面，容纳所有智能体</strong><br/>内置二十个智能体，任何兼容 ACP 的智能体都能加入——全部呈现为同一套结构化对话，而不是一个终端。</td>
    <td width="50%" valign="top">🔎 <strong>会话随你流转</strong><br/>导入、搜索、续接每个智能体留在磁盘上的历史，还能把它交给另一个智能体接着做。</td>
  </tr>
  <tr>
    <td width="50%" valign="top">🤝 <strong>智能体协同工作</strong><br/>一个 <code>@</code> 就能跨智能体委派，也可以把待办任务排进队列，在各自的工作树里无人值守地跑。</td>
    <td width="50%" valign="top">🌍 <strong>随时随地</strong><br/>桌面应用、自托管服务器或 Docker，iPhone、iPad 与 Android——还有 Telegram、飞书和微信。</td>
  </tr>
</table>

## 🆚 与上游 Codeg 的差异

[YoYoCode](https://github.com/ijry/YoYoCode) 是 [spacering-net/codeg](https://github.com/spacering-net/codeg) 的分支。上游的全部功能这里都有，此外还新增：

| 功能 | 说明 |
|---|---|
| **📬 持久化、由后端接管的消息队列** | 队列的认领与发送完全由 Rust 后端控制——原子认领 + 发送确认、陈旧保存防复活，启动 / 每 30 秒扫描 / 保存与回合状态变化时触发投递。即使没有窗口打开、没有连接，它也会自行续会话建连，排队任务照常无人值守地跑完。 |
| **⏸️ 停止时扣住、出错后续跑** | 手动停止回合会把排队消息扣住，不让它们尾随到下一轮；执行失败的回合停在持久化的恢复点上，可在原上下文继续，只有真正成功后才释放后续消息。 |
| **⏰ 定时发送会话消息** | 给消息设好时间，到点自动发送，内置 30 分钟 / 2 小时预设。尤其适合额度重置后无人值守自动发送会话——定时消息在到点前不会阻挡队列里的其他消息。 |
| **🌐 Tailscale Funnel 公网访问** | 一键把 Web 服务发布为公网 HTTPS 地址——含登录授权、设备审批与 DNS 问题区分，以及自有映射的清理。**MCode v2** 配对二维码跟随当前地址并携带访问令牌。 |
| **📷 新增完善的截图工具** | 冻结屏幕后，可按叠放顺序从屏幕上的窗口中挑选选区（悬停预览），也可自由框选；选定后可移动、缩放、标注、钉在屏幕上、保存或复制。macOS 上通过短生命周期的鉴权 helper 使用 ScreenCaptureKit 原生捕获。 |
| **🧠 模型切换与 ZCode 供应商** | 会话内的模型切换会持久化并显示在对话记录中；ZCode 设置新增供应商下拉，可把 `ZCODE_PROVIDER` 固定到指定账号。 |
| **📚 漫画工作台** | 漫画工作台的创作流程改进。 |

分支侧改动的完整清单及与上游的同步方式，见 [PLUS-PATCHES.md](./docs/PLUS-PATCHES.md)。

## ✨ 功能特性

<table>
<tr>
<td width="50%" valign="middle">

### 个人助手

有自己人设与记忆的助手。可单独聊天，也能在任意会话里 `@` 它；它会分派工作，一路跟到 PR。

[文档 →](https://docs.codeg.app/zh/guide/assistants) · [偏好设置 →](https://docs.codeg.app/zh/guide/assistant-preferences)

</td>
<td width="50%" valign="middle">

- **分派工作**并检查结果
- **盯住 PR**，转达评审意见
- **替你回答**智能体的提问
- **早报**让你随时了解进展

</td>
</tr>
<tr>
<td width="50%" valign="middle">

### 一个界面，容纳所有智能体

二十个内置智能体，兼容任意 ACP 智能体。工具卡片、实时 diff 与交互式回复，尽在同一界面。

[文档 →](https://ijry.github.io/yoyocode-docs/zh/guide/supported-agents) · [自定义智能体 →](https://ijry.github.io/yoyocode-docs/zh/guide/custom-agents) · [界面渲染 →](https://ijry.github.io/yoyocode-docs/zh/guide/skills#cards-tables-and-charts-in-replies)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./docs/images/features/agents-dark.gif" />
  <img src="./docs/images/features/agents-light.gif" alt="一个界面，容纳所有智能体" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### 每个会话，都搜得到

一键导入、搜索和续聊历史会话。用 `@` 跨智能体分享上下文，用标签整理对话。

[文档 →](https://ijry.github.io/yoyocode-docs/zh/guide/aggregation) · [标签 →](https://ijry.github.io/yoyocode-docs/zh/guide/workspace#tag-conversations)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./docs/images/features/sessions-dark.gif" />
  <img src="./docs/images/features/sessions-light.gif" alt="每个会话，都搜得到" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### 多智能体协作

用 `@` 委派任务，让多个智能体并行协作，进度实时汇入当前对话。

[文档 →](https://ijry.github.io/yoyocode-docs/zh/guide/multi-agent)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./docs/images/features/multi-agent-dark.gif" />
  <img src="./docs/images/features/multi-agent-light.gif" alt="多智能体协作" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### 无人值守的待办任务

任务独享工作树，可立即执行或定时启动。智能体完成工作，你来验收改动。

[文档 →](https://ijry.github.io/yoyocode-docs/zh/guide/tasks) · [自动处理 →](https://ijry.github.io/yoyocode-docs/zh/guide/repository#let-it-pick-items-up-by-itself)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./docs/images/features/todos-dark.gif" />
  <img src="./docs/images/features/todos-light.gif" alt="无人值守的待办任务" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### 无限画布

在无限画布上摆放对话、文件、终端与便签，让多个智能体的工作一目了然。

[文档 →](https://ijry.github.io/yoyocode-docs/zh/guide/canvas)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./docs/images/features/canvas-dark.gif" />
  <img src="./docs/images/features/canvas-light.gif" alt="无限画布" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### 桌面、服务器、手机与聊天

支持桌面、服务器、Docker 与移动端，也能通过 Telegram、飞书和微信与智能体对话。

[文档 →](https://ijry.github.io/yoyocode-docs/zh/getting-started/deployment) · [远端工作区 →](https://ijry.github.io/yoyocode-docs/zh/guide/workspace#desktop-and-browser) · [getmcode.lingyun.net →](https://getmcode.lingyun.net) · [消息渠道 →](https://ijry.github.io/yoyocode-docs/zh/guide/chat-channels)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./docs/images/features/anywhere-dark.gif" />
  <img src="./docs/images/features/anywhere-light.gif" alt="桌面、服务器、手机与聊天" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Office 文档与科学研究

生成 Office 文档并实时预览，直接查看 PDF。内置科研技能，任意智能体都能调用。

[文档 →](https://ijry.github.io/yoyocode-docs/zh/guide/office) · [科学研究 →](https://ijry.github.io/yoyocode-docs/zh/guide/research)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./docs/images/features/office-dark.gif" />
  <img src="./docs/images/features/office-light.gif" alt="Office 文档与科学研究" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### 浏览器与电脑操作

从桌面内置浏览器分享页面与报错，用电脑操作（预览版）让智能体操作共享窗口。

[文档 →](https://ijry.github.io/yoyocode-docs/zh/guide/browser) · [电脑操作 →](https://ijry.github.io/yoyocode-docs/zh/guide/computer-use)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./docs/images/features/browser-dark.gif" />
  <img src="./docs/images/features/browser-light.gif" alt="浏览器与电脑操作" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### 命令行与 CI

`yoyo-cli` 将脚本与 CI 接入正在运行的 YoYoCode，输出智能体回复或 JSON 事件。

[文档 →](https://ijry.github.io/yoyocode-docs/zh/guide/command-line)

</td>
<td width="50%" valign="middle">

```bash
yoyo-cli -a codex \
  -p "Review the latest commit"

git diff | yoyo-cli -a codex \
  -p "Review this diff"
```

</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Extensions

Add panels, commands, themes, and hooks to Codeg, or give agents new tools. Install from the extension center, npm, or GitHub.

[Docs →](https://docs.codeg.app/guide/extensions) · [Write one →](https://docs.codeg.app/reference/extensions/) · [Let an agent write it →](https://docs.codeg.app/reference/extensions/#let-an-agent-write-it)

</td>
<td width="50%" valign="middle">

```bash
codeg-cli extension init my-board \
  --template panel --id acme.my-board
cd my-board
npm install && npm run build
codeg-cli extension dev dist
```

</td>
</tr>
</table>

**还有这些：**

- **[完整的工程闭环](https://ijry.github.io/yoyocode-docs/zh/guide/workspace)** — 代码编辑器、实时 diff、[Git 与工作树](https://ijry.github.io/yoyocode-docs/zh/guide/git)、三栏合并编辑器、终端与分屏
- **[仓库面板](https://ijry.github.io/yoyocode-docs/zh/guide/repository)** — GitHub、GitLab、Gitea 与 Forgejo 的议题、拉取请求、检查与合并；任意议题或 PR 都能变成待办任务
- **[自动化](https://ijry.github.io/yoyocode-docs/zh/guide/automations)** — 把配置好的输入框存成自动化，按 cron 计划或手动触发、无界面运行
- **[Token 用量](https://ijry.github.io/yoyocode-docs/zh/guide/token-usage)** — 趋势与缓存命中率、活跃热力图、按文件夹、智能体、模型与会话的分项统计，以及按 API 标价估算的花费
- **[分叉与插话](https://ijry.github.io/yoyocode-docs/zh/guide/workspace#follow-along-%E2%80%94-the-conversation)** — 在支持的智能体上，从已完成的回复分叉出新会话，或者在回合进行中插进一条消息
- **[技能](https://ijry.github.io/yoyocode-docs/zh/guide/skills) 与 [MCP](https://ijry.github.io/yoyocode-docs/zh/guide/mcp)** — 按智能体启用的技能包、本地 MCP 扫描，以及注册表搜索与安装
- **[项目启动器](https://ijry.github.io/yoyocode-docs/zh/guide/project-boot)** — 可视化创建新项目，并实时预览
- **[通知与提醒](https://ijry.github.io/yoyocode-docs/zh/reference/settings/general#desktop-notifications)** — 回合结束或智能体需要你时，发出桌面通知和提示音，并让任务栏按钮闪烁、Dock 图标跳动
- **[外观自定义](https://ijry.github.io/yoyocode-docs/zh/reference/settings/appearance)** — 十二套主题都能逐个色彩 token 重新调色，还有壁纸、圆角、聊天区域宽度、自定义 CSS 与桌面宠物——界面支持十种语言
- **[备份与同步](https://ijry.github.io/yoyocode-docs/zh/reference/settings/system#backup-restore)** — 可加密的备份，以及通过文件或你自己的 WebDAV 服务器在多台机器之间同步配置
- **[URL Scheme](./docs/url-scheme.md)** — 用 `yoyocode://session/<id>` 从其它应用直接打开一个会话（桌面端）
- **还有更多** — 几乎每个版本都有新东西；完整清单见 [发布说明](https://github.com/ijry/YoYoCode/releases)

## 🤖 支持的智能体

YoYoCode 通过 [Agent Client Protocol](https://agentclientprotocol.com) 与每个智能体对话，所以它们拿到的都是同一套结构化界面。内置二十个，其中大部分 YoYoCode 都能替你安装、锁定版本并更新：

<p>
  <a href="https://www.anthropic.com/claude-code"><kbd><img src="./docs/images/agents/claude-code.svg" alt="" width="16" valign="middle" /> Claude Code</kbd></a> &nbsp;
  <a href="https://github.com/openai/codex"><kbd><img src="./docs/images/agents/codex.svg" alt="" width="16" valign="middle" /> Codex</kbd></a> &nbsp;
  <a href="https://github.com/google-gemini/gemini-cli"><kbd><img src="./docs/images/agents/gemini-cli.svg" alt="" width="16" valign="middle" /> Gemini CLI</kbd></a> &nbsp;
  <a href="https://openclaw.ai"><kbd><img src="./docs/images/agents/openclaw.svg" alt="" width="16" valign="middle" /> OpenClaw</kbd></a> &nbsp;
  <a href="https://opencode.ai"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="./docs/images/agents/opencode-dark.svg" /><img src="./docs/images/agents/opencode.svg" alt="" width="16" valign="middle" /></picture> OpenCode</kbd></a> &nbsp;
  <a href="https://cline.bot"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="./docs/images/agents/cline-dark.svg" /><img src="./docs/images/agents/cline.svg" alt="" width="16" valign="middle" /></picture> Cline</kbd></a> &nbsp;
  <a href="https://hermes-agent.nousresearch.com"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="./docs/images/agents/hermes-agent-dark.svg" /><img src="./docs/images/agents/hermes-agent.svg" alt="" width="16" valign="middle" /></picture> Hermes Agent</kbd></a> &nbsp;
  <a href="https://www.codebuddy.ai"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="./docs/images/agents/codebuddy-dark.svg" /><img src="./docs/images/agents/codebuddy.svg" alt="" width="16" valign="middle" /></picture> CodeBuddy</kbd></a> &nbsp;
  <a href="https://www.kimi.com/code"><kbd><img src="./docs/images/agents/kimi-code.svg" alt="" width="16" valign="middle" /> Kimi Code</kbd></a> &nbsp;
  <a href="./docs/agents/minimax-code.md"><kbd><img src="./docs/images/agents/minimax-code.svg" alt="" width="16" valign="middle" /> MiniMax Code</kbd></a> &nbsp;
  <a href="https://pi.dev"><kbd><img src="./docs/images/agents/pi.svg" alt="" width="16" valign="middle" /> Pi</kbd></a> &nbsp;
  <a href="https://x.ai/cli"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="./docs/images/agents/grok-dark.svg" /><img src="./docs/images/agents/grok.svg" alt="" width="16" valign="middle" /></picture> Grok</kbd></a> &nbsp;
  <a href="https://cursor.com/cli"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="./docs/images/agents/cursor-dark.svg" /><img src="./docs/images/agents/cursor.svg" alt="" width="16" valign="middle" /></picture> Cursor</kbd></a> &nbsp;
  <a href="https://deepseek-harness.github.io/deepseek-harness/"><kbd><img src="./docs/images/agents/deepseek-harness.svg" alt="" width="16" valign="middle" /> DeepSeek Harness</kbd></a> &nbsp;
  <a href="https://qoder.com"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="./docs/images/agents/qoder-dark.svg" /><img src="./docs/images/agents/qoder.svg" alt="" width="16" valign="middle" /></picture> Qoder</kbd></a> &nbsp;
  <a href="https://antigravity.google"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="./docs/images/agents/google-antigravity-dark.svg" /><img src="./docs/images/agents/google-antigravity.svg" alt="" width="16" valign="middle" /></picture> Google Antigravity</kbd></a> &nbsp;
  <a href="https://kiro.dev/cli/"><kbd><img src="./docs/images/agents/kiro.svg" alt="" width="16" valign="middle" /> Kiro CLI</kbd></a> &nbsp;
  <a href="./docs/agents/zcode.md"><kbd><img src="./docs/images/agents/zcode.svg" alt="" width="16" valign="middle" /> ZCode</kbd></a> &nbsp;
  <a href="https://docs.trae.cn/cli_about-trae-code-cli-2"><kbd><img src="./docs/images/agents/trae.svg" alt="" width="16" valign="middle" /> TRAE CLI</kbd></a> &nbsp;
  <a href="https://commandcode.ai"><kbd><img src="./docs/images/agents/command-code.svg" alt="" width="16" valign="middle" /> Command Code</kbd></a> &nbsp;
  <a href="https://ijry.github.io/yoyocode-docs/zh/guide/custom-agents"><kbd>+ 任意 ACP 智能体</kbd></a>
</p>

名单之外的呢？从公开的 ACP 注册表里挑一个，或者粘贴它的 distribution JSON——YoYoCode 会安装它、预检它能否启动，然后像对待内置智能体一样对待它。各自的运行环境要求以及会话在磁盘上的存放位置，见 [支持的智能体](https://ijry.github.io/yoyocode-docs/zh/guide/supported-agents)。

## 📦 安装

**桌面端** — macOS、Windows 与 Linux 的安装包都在 [Releases](https://github.com/ijry/YoYoCode/releases/latest)，安装步骤见 [安装](https://ijry.github.io/yoyocode-docs/zh/getting-started/installation)。

**服务器** — 无界面运行 YoYoCode，用任意浏览器访问。Linux 或 macOS：

```bash
curl -fsSL https://raw.githubusercontent.com/ijry/YoYoCode/main/install.sh | bash
CODEG_STATIC_DIR=/usr/local/share/codeg/web yoyocode-server
```

Windows（PowerShell）：

```powershell
irm https://raw.githubusercontent.com/ijry/YoYoCode/main/install.ps1 | iex
$env:CODEG_STATIC_DIR="$env:LOCALAPPDATA\yoyocode-server\web"; yoyocode-server
```

**Docker** — 同一个服务器，装进一个容器：

```bash
docker run -d -p 18989:18989 -v codeg-data:/data ghcr.io/ijry/YoYoCode:latest
```

无论哪种方式，都在浏览器里打开 `http://<host>:18989`，输入服务器启动时打印的访问令牌（容器用 `docker logs` 查看）；也可以用 `CODEG_TOKEN` 自己指定。

**移动端** — 从 [getmcode.lingyun.net](https://getmcode.lingyun.net) 获取移动端应用，然后指向桌面应用的**Web 服务**或你自己的 `yoyocode-server`：填 URL 和 token 即可。配对步骤见[getmcode.lingyun.net](https://getmcode.lingyun.net)。

Compose、预编译二进制、源码构建与就地升级见 [部署](https://ijry.github.io/yoyocode-docs/zh/getting-started/deployment)；环境变量见 [配置](https://ijry.github.io/yoyocode-docs/zh/getting-started/configuration)。

## 🤝 参与贡献

欢迎提交 issue 与 pull request。想自己构建 YoYoCode，可以从 [开发](https://ijry.github.io/yoyocode-docs/zh/reference/development) 与 [架构](https://ijry.github.io/yoyocode-docs/zh/reference/architecture) 开始。

<a href="https://github.com/ijry/YoYoCode/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=ijry/YoYoCode" alt="YoYoCode 贡献者" />
</a>

## ⭐ Star 历史

<a href="https://www.star-history.com/?repos=ijry%2FYoYoCode&type=date&releases=&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&legend=bottom-right" />
   <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&legend=bottom-right" />
 </picture>
</a>

## 🙏 鸣谢

- [Agent Client Protocol](https://agentclientprotocol.com)：YoYoCode 得以连接所有受支持智能体的基础
- [Superpowers](https://github.com/obra/superpowers)：为 YoYoCode 的专家技能模块提供支持
- [OfficeCLI](https://github.com/iOfficeAI/OfficeCLI)：为 YoYoCode 的 Office 文档工作流提供支持
- [scientific-agent-skills](https://github.com/K-Dense-AI/scientific-agent-skills)：为 YoYoCode 的科学研究技能提供支持（MIT 许可的子集）
- [json-render](https://github.com/vercel-labs/json-render)：为 YoYoCode 的界面渲染（卡片、表格与图表）提供支持
- [cua-driver](https://github.com/trycua/cua)：为 YoYoCode 的电脑操作提供支持

## 📜 许可证

Apache-2.0，详见 [LICENSE](./LICENSE)。
