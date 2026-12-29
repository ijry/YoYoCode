<h1 align="center">
  <a href="https://ijry.github.io/yoyocode-docs"><img src="../../public/icon.svg" alt="YoYoCode logo" width="64" align="absmiddle" /></a> YoYoCode
</h1>

<p align="center">
  <a href="https://github.com/ijry/YoYoCode"><img src="https://img.shields.io/github/stars/ijry/YoYoCode?style=flat&color=e91e63" alt="GitHub stars" /></a>
  <a href="https://github.com/ijry/YoYoCode/releases/latest"><img src="https://img.shields.io/github/v/release/ijry/YoYoCode?style=flat&color=e91e63" alt="Latest release" /></a>
  <a href="https://github.com/ijry/YoYoCode/releases"><img src="https://img.shields.io/github/downloads/ijry/YoYoCode/total?style=flat&color=e91e63" alt="Total downloads" /></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/ijry/YoYoCode?style=flat&color=e91e63" alt="License" /></a>
  <a href="https://ijry.github.io/yoyocode-docs"><img src="https://img.shields.io/badge/docs-yoyocode--docs-3451b2?style=flat" alt="Documentation" /></a>
  <a href="https://ijry.github.io/yoyocode-docs/getting-started/installation"><img src="https://img.shields.io/badge/macOS%20%7C%20Windows%20%7C%20Linux%20%7C%20Docker%20%7C%20iOS%20%7C%20Android-03a9f4?style=flat" alt="Platforms: macOS, Windows, Linux, Docker, iOS, Android" /></a>
</p>

<p align="center">
  <sub><a href="./README.en.md">English</a> · <a href="../../README.md">简体中文</a> · <a href="./README.zh-TW.md">繁體中文</a> · <a href="./README.ja.md">日本語</a> · <strong>한국어</strong> · <a href="./README.es.md">Español</a> · <a href="./README.de.md">Deutsch</a> · <a href="./README.fr.md">Français</a> · <a href="./README.pt.md">Português</a> · <a href="./README.ar.md">العربية</a></sub>
</p>

<p align="center">
  <strong>멀티 에이전트 코딩 워크스페이스.</strong><br/>
  모든 AI 코딩 에이전트를 한곳에서 실행하고, 서로 협업하게 만듭니다.
</p>

<h3 align="center"><a href="https://github.com/ijry/YoYoCode/releases/latest"><ins>YoYoCode 다운로드</ins></a> · <a href="https://ijry.github.io/yoyocode-docs"><ins>문서</ins></a> · <a href="https://getmcode.lingyun.net"><ins>App · getmcode.lingyun.net</ins></a></h3>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/workspace-dark.png" />
    <img src="../images/workspace-light.png" alt="YoYoCode 워크스페이스: 에이전트와의 대화 옆에 해당 에이전트의 실시간 diff와 프로젝트 파일이 놓인 모습" width="960" />
  </picture>
</p>

<table>
  <tr>
    <td width="50%" valign="top">🧩 <strong>모든 에이전트를 하나의 인터페이스로</strong><br/>스무 개의 에이전트가 기본 내장되어 있고, ACP 에이전트라면 무엇이든 합류할 수 있습니다 — 모두 터미널이 아닌, 같은 구조화된 대화로 표시됩니다.</td>
    <td width="50%" valign="top">🔎 <strong>에이전트를 넘나드는 세션</strong><br/>에이전트마다 디스크에 남겨 두는 기록을 가져와 검색하고 이어서 진행한 다음, 다른 에이전트에게 넘겨주세요.</td>
  </tr>
  <tr>
    <td width="50%" valign="top">🤝 <strong>함께 일하는 에이전트</strong><br/><code>@</code> 하나로 에이전트 간에 작업을 위임하거나, 각자의 워크트리에서 무인으로 실행되는 할 일을 대기열에 넣으세요.</td>
    <td width="50%" valign="top">🌍 <strong>어디서 일하든</strong><br/>데스크톱 앱, 자체 호스팅 서버나 Docker, iPhone, iPad, Android에서 — 그리고 Telegram, Lark 또는 WeChat에서도.</td>
  </tr>
</table>

## 🆚 상위 Codeg 와의 차이점

[YoYoCode](https://github.com/ijry/YoYoCode) 는 [spacering-net/codeg](https://github.com/spacering-net/codeg) 의 포크입니다. 상위의 모든 기능이 그대로 있으며, 다음이 추가되었습니다:

| 기능 | 설명 |
|---|---|
| **📬 백엔드가 관리하는 영속 메시지 큐** | 큐의 점유와 전송은 Rust 백엔드가 완전히 관리합니다 — 원자적 점유와 전송 확인, 오래된 저장 데이터 부활 방지, 시작 / 30초 스캔 / 세션 상태 변화 시 전송 트리거. 창이나 연결이 열려 있지 않아도 스스로 세션을 열고 재연결하여 대기 중인 작업을 무인으로 완료합니다. |
| **⏸️ 중지 시 보류, 오류 후 재개** | 턴을 수동으로 중지하면 대기 중인 메시지가 다음 턴으로 흘러가지 않도록 보류합니다. 실패한 턴은 영속화된 복구 지점에서 멈추고 같은 맥락에서 재개할 수 있으며, 이후 메시지는 실제 성공 후에만 해제됩니다. |
| **⏰ 세션 메시지 예약 전송** | 메시지에 전송 시각을 설정하면 자동으로 전송됩니다. 30분 / 2시간 프리셋을 기본 제공합니다. 할당량이 초기화된 직후 무인 전송에 특히 적합합니다 — 예약 메시지는 시각이 되기 전까지 큐의 다른 작업을 막지 않습니다. |
| **🌐 Tailscale Funnel 공개 접근** | Web 서비스를 원 클릭으로 공개 HTTPS 주소에 게시합니다. 로그인 인증, 기기 승인과 DNS 문제 구분, 자체 매핑 정리까지 처리합니다. **MCode v2** 페어링 QR 코드는 현재 주소를 따라가며 액세스 토큰을 포함합니다. |
| **📷 완성도 높은 스크린샷 도구** | 화면을 고정한 뒤 겹침 순서대로 화면의 창에서 선택(호버 미리보기)하거나 자유롭게 영역을 드래그해 선택할 수 있습니다. 선택 후 이동, 크기 조절, 주석, 화면 고정, 저장, 복사가 가능합니다. macOS에서는 수명이 짧은 인증 헬퍼가 ScreenCaptureKit로 네이티브 캡처를 수행합니다. |
| **🧠 모델 전환과 ZCode 공급자** | 세션 내 모델 전환은 영속화되어 대화 기록에 표시됩니다. ZCode 설정에 공급자 드롭다운을 추가하여 `ZCODE_PROVIDER` 를 특정 계정에 고정할 수 있습니다. |
| **📚 만화 워크벤치** | 만화 워크벤치의 창작 흐름을 개선했습니다. |

포크 측 변경 사항의 전체 목록과 상위 동기화 방식은 [PLUS-PATCHES.md](../../docs/PLUS-PATCHES.md) 를 참조하세요.

## ✨ 주요 기능

<table>
<tr>
<td width="50%" valign="middle">

### 개인 어시스턴트

자신만의 페르소나와 기억을 가진 어시스턴트. 전용 페이지에서 대화하거나 어느 대화에서든 `@`로 부를 수 있고, 일을 나눠 맡겨 PR까지 챙깁니다.

[문서 →](https://docs.codeg.app/guide/assistants) · [환경설정 →](https://docs.codeg.app/guide/assistant-preferences)

</td>
<td width="50%" valign="middle">

- **일을 나눠 맡기고** 결과를 확인
- **PR을 지켜보며** 리뷰 피드백을 전달
- 에이전트의 **질문에 대신 답변**
- **아침 브리핑**으로 진행 상황 공유

</td>
</tr>
<tr>
<td width="50%" valign="middle">

### 모든 에이전트를 하나의 인터페이스로

내장 에이전트 20개와 모든 ACP 에이전트를 한 화면에서. 도구 카드, 실시간 diff, 대화형 응답을 제공합니다.

[문서 →](https://ijry.github.io/yoyocode-docs/guide/supported-agents) · [커스텀 에이전트 →](https://ijry.github.io/yoyocode-docs/guide/custom-agents) · [UI 렌더링 →](https://ijry.github.io/yoyocode-docs/guide/skills#cards-tables-and-charts-in-replies)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/agents-dark.gif" />
  <img src="../images/features/agents-light.gif" alt="모든 에이전트를 하나의 인터페이스로" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### 모든 세션을 검색할 수 있게

기록을 가져오고 검색하고 이어서 대화하세요. `@`로 다른 에이전트와 세션을 공유하고 태그로 정리하세요.

[문서 →](https://ijry.github.io/yoyocode-docs/guide/aggregation) · [태그 →](https://ijry.github.io/yoyocode-docs/guide/workspace#tag-conversations)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/sessions-dark.gif" />
  <img src="../images/features/sessions-light.gif" alt="모든 세션을 검색할 수 있게" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### 멀티 에이전트 협업

`@`로 작업을 위임하세요. 여러 에이전트가 나란히 작업하고 진행 상황을 대화에 실시간으로 전합니다.

[문서 →](https://ijry.github.io/yoyocode-docs/guide/multi-agent)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/multi-agent-dark.gif" />
  <img src="../images/features/multi-agent-light.gif" alt="멀티 에이전트 협업" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### 무인으로 실행되는 할 일

독립된 워크트리에서 작업을 즉시 실행하거나 예약하세요. 에이전트가 작업하면 변경 사항을 검토하고 승인하세요.

[문서 →](https://ijry.github.io/yoyocode-docs/guide/tasks) · [자동 처리 →](https://ijry.github.io/yoyocode-docs/guide/repository#let-it-pick-items-up-by-itself)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/todos-dark.gif" />
  <img src="../images/features/todos-light.gif" alt="무인으로 실행되는 할 일" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### 무한 캔버스

대화, 파일, 터미널, 메모를 무한한 보드에 배치하세요. 모든 에이전트의 작업을 한눈에 볼 수 있습니다.

[문서 →](https://ijry.github.io/yoyocode-docs/guide/canvas)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/canvas-dark.gif" />
  <img src="../images/features/canvas-light.gif" alt="무한 캔버스" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### 데스크톱·서버·모바일·채팅

데스크톱, 서버, Docker, 모바일에서 사용하세요. Telegram, Lark, WeChat으로도 에이전트와 대화하세요.

[문서 →](https://ijry.github.io/yoyocode-docs/getting-started/deployment) · [원격 워크스페이스 →](https://ijry.github.io/yoyocode-docs/guide/workspace#desktop-and-browser) · [getmcode.lingyun.net →](https://getmcode.lingyun.net) · [채팅 채널 →](https://ijry.github.io/yoyocode-docs/guide/chat-channels)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/anywhere-dark.gif" />
  <img src="../images/features/anywhere-light.gif" alt="데스크톱·서버·모바일·채팅" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Office 문서와 과학 연구

Office 파일을 만들고 실시간으로 미리 보며 PDF도 열어 보세요. 연구 스킬은 모든 에이전트가 사용합니다.

[문서 →](https://ijry.github.io/yoyocode-docs/guide/office) · [과학 연구 →](https://ijry.github.io/yoyocode-docs/guide/research)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/office-dark.gif" />
  <img src="../images/features/office-light.gif" alt="Office 문서와 과학 연구" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### 브라우저와 컴퓨터 사용

데스크톱 브라우저에서 페이지와 오류를 공유하세요. 컴퓨터 사용(미리보기)으로 공유 창도 조작할 수 있습니다.

[문서 →](https://ijry.github.io/yoyocode-docs/guide/browser) · [컴퓨터 사용 →](https://ijry.github.io/yoyocode-docs/guide/computer-use)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/browser-dark.gif" />
  <img src="../images/features/browser-light.gif" alt="브라우저와 컴퓨터 사용" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### 명령줄과 CI

`yoyo-cli`로 스크립트나 CI에서 실행 중인 YoYoCode에 요청하세요. 응답이나 JSON 이벤트를 출력합니다.

[문서 →](https://ijry.github.io/yoyocode-docs/guide/command-line)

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

### 확장

Codeg에 패널, 명령, 테마, 훅을 추가하거나 에이전트에 새 도구를 제공합니다. 확장 센터, npm, GitHub에서 설치할 수 있습니다.

[문서 →](https://docs.codeg.app/guide/extensions) · [확장 만들기 →](https://docs.codeg.app/reference/extensions/) · [에이전트에게 맡기기 →](https://docs.codeg.app/reference/extensions/#let-an-agent-write-it)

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

**함께 들어 있는 기능:**

- **[엔지니어링의 전 과정](https://ijry.github.io/yoyocode-docs/guide/workspace)** — 코드 편집기, 실시간 diff, [Git과 워크트리](https://ijry.github.io/yoyocode-docs/guide/git), 3패널 병합 편집기, 터미널, 분할 보기
- **[리포지토리 패널](https://ijry.github.io/yoyocode-docs/guide/repository)** — GitHub, GitLab, Gitea, Forgejo의 이슈, 풀 리퀘스트, 검사 항목, 병합을 다루고, 어떤 이슈나 PR이든 할 일로 만들 수 있습니다
- **[자동화](https://ijry.github.io/yoyocode-docs/guide/automations)** — 설정을 마친 입력창을 저장해 cron 일정에 따라 또는 필요할 때 헤드리스로 실행합니다
- **[토큰 사용량](https://ijry.github.io/yoyocode-docs/guide/token-usage)** — 추이, 캐시 적중률, 활동 히트맵, 폴더·에이전트·모델·세션별 사용량, 그리고 API 정가 기준 예상 비용
- **[분기와 끼어들기](https://ijry.github.io/yoyocode-docs/guide/workspace#follow-along-%E2%80%94-the-conversation)** — 지원하는 에이전트에서는 완료된 답변에서 대화를 분기하거나, 아직 실행 중인 턴에 메시지를 끼워 넣을 수 있습니다
- **[스킬](https://ijry.github.io/yoyocode-docs/guide/skills) & [MCP](https://ijry.github.io/yoyocode-docs/guide/mcp)** — 에이전트별 스킬 팩, 로컬 MCP 스캔, 레지스트리 검색과 설치
- **[프로젝트 부트](https://ijry.github.io/yoyocode-docs/guide/project-boot)** — 실시간 미리보기와 함께 새 프로젝트의 뼈대를 시각적으로 만듭니다
- **[알림](https://ijry.github.io/yoyocode-docs/reference/settings/general#desktop-notifications)** — 턴이 끝나거나 에이전트가 나를 필요로 할 때 데스크톱 알림과 알림음, 깜박이는 작업 표시줄 버튼, 튀어 오르는 Dock 아이콘으로 알려 줍니다
- **[내 취향대로](https://ijry.github.io/yoyocode-docs/reference/settings/appearance)** — 토큰 단위로 색을 바꿀 수 있는 열두 가지 테마, 배경화면, 모서리 둥글기, 채팅 너비, 사용자 지정 CSS, 데스크톱 펫 — 열 가지 인터페이스 언어 중 어느 언어로든
- **[백업과 동기화](https://ijry.github.io/yoyocode-docs/reference/settings/system#backup-restore)** — 암호화된 백업, 그리고 파일이나 직접 운영하는 WebDAV 서버를 통한 컴퓨터 간 설정 동기화
- **[URL 스킴](../../docs/url-scheme.md)** — `yoyocode://session/<id>`로 다른 앱에서 대화를 엽니다(데스크톱)
- **그 밖에도** — 거의 모든 릴리스마다 새로운 것이 더해집니다. 전체 목록은 [릴리스 노트](https://github.com/ijry/YoYoCode/releases)에 있습니다

## 🤖 지원 에이전트

YoYoCode는 모든 에이전트와 [Agent Client Protocol](https://agentclientprotocol.com)로 통신하므로, 에이전트마다 같은 구조화된 인터페이스를 갖습니다. 스무 개가 기본 내장되어 있으며, 그중 대부분은 YoYoCode가 대신 설치하고, 버전을 고정하고, 업데이트합니다:

<p>
  <a href="https://www.anthropic.com/claude-code"><kbd><img src="../images/agents/claude-code.svg" alt="" width="16" valign="middle" /> Claude Code</kbd></a> &nbsp;
  <a href="https://github.com/openai/codex"><kbd><img src="../images/agents/codex.svg" alt="" width="16" valign="middle" /> Codex</kbd></a> &nbsp;
  <a href="https://github.com/google-gemini/gemini-cli"><kbd><img src="../images/agents/gemini-cli.svg" alt="" width="16" valign="middle" /> Gemini CLI</kbd></a> &nbsp;
  <a href="https://openclaw.ai"><kbd><img src="../images/agents/openclaw.svg" alt="" width="16" valign="middle" /> OpenClaw</kbd></a> &nbsp;
  <a href="https://opencode.ai"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="../images/agents/opencode-dark.svg" /><img src="../images/agents/opencode.svg" alt="" width="16" valign="middle" /></picture> OpenCode</kbd></a> &nbsp;
  <a href="https://cline.bot"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="../images/agents/cline-dark.svg" /><img src="../images/agents/cline.svg" alt="" width="16" valign="middle" /></picture> Cline</kbd></a> &nbsp;
  <a href="https://hermes-agent.nousresearch.com"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="../images/agents/hermes-agent-dark.svg" /><img src="../images/agents/hermes-agent.svg" alt="" width="16" valign="middle" /></picture> Hermes Agent</kbd></a> &nbsp;
  <a href="https://www.codebuddy.ai"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="../images/agents/codebuddy-dark.svg" /><img src="../images/agents/codebuddy.svg" alt="" width="16" valign="middle" /></picture> CodeBuddy</kbd></a> &nbsp;
  <a href="https://www.kimi.com/code"><kbd><img src="../images/agents/kimi-code.svg" alt="" width="16" valign="middle" /> Kimi Code</kbd></a> &nbsp;
  <a href="../agents/minimax-code.md"><kbd><img src="../images/agents/minimax-code.svg" alt="" width="16" valign="middle" /> MiniMax Code</kbd></a> &nbsp;
  <a href="https://pi.dev"><kbd><img src="../images/agents/pi.svg" alt="" width="16" valign="middle" /> Pi</kbd></a> &nbsp;
  <a href="https://x.ai/cli"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="../images/agents/grok-dark.svg" /><img src="../images/agents/grok.svg" alt="" width="16" valign="middle" /></picture> Grok</kbd></a> &nbsp;
  <a href="https://cursor.com/cli"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="../images/agents/cursor-dark.svg" /><img src="../images/agents/cursor.svg" alt="" width="16" valign="middle" /></picture> Cursor</kbd></a> &nbsp;
  <a href="https://deepseek-harness.github.io/deepseek-harness/"><kbd><img src="../images/agents/deepseek-harness.svg" alt="" width="16" valign="middle" /> DeepSeek Harness</kbd></a> &nbsp;
  <a href="https://qoder.com"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="../images/agents/qoder-dark.svg" /><img src="../images/agents/qoder.svg" alt="" width="16" valign="middle" /></picture> Qoder</kbd></a> &nbsp;
  <a href="https://antigravity.google"><kbd><picture><source media="(prefers-color-scheme: dark)" srcset="../images/agents/google-antigravity-dark.svg" /><img src="../images/agents/google-antigravity.svg" alt="" width="16" valign="middle" /></picture> Google Antigravity</kbd></a> &nbsp;
  <a href="https://kiro.dev/cli/"><kbd><img src="../images/agents/kiro.svg" alt="" width="16" valign="middle" /> Kiro CLI</kbd></a> &nbsp;
  <a href="../agents/zcode.md"><kbd><img src="../images/agents/zcode.svg" alt="" width="16" valign="middle" /> ZCode</kbd></a> &nbsp;
  <a href="https://docs.trae.cn/cli_about-trae-code-cli-2"><kbd><img src="../images/agents/trae.svg" alt="" width="16" valign="middle" /> TRAE CLI</kbd></a> &nbsp;
  <a href="https://commandcode.ai"><kbd><img src="../images/agents/command-code.svg" alt="" width="16" valign="middle" /> Command Code</kbd></a> &nbsp;
  <a href="https://ijry.github.io/yoyocode-docs/guide/custom-agents"><kbd>+ 모든 ACP 에이전트</kbd></a>
</p>

목록에 없나요? 공개 ACP 레지스트리에서 아무 에이전트나 고르거나, 그 에이전트의 distribution JSON을 붙여넣으세요 — YoYoCode가 설치하고, 실행되는지 확인한 뒤, 내장 에이전트처럼 다룹니다. 각 에이전트의 실행 환경 요구 사항과 세션 보관 위치는 [지원 에이전트](https://ijry.github.io/yoyocode-docs/guide/supported-agents)를 참고하세요.

## 📦 설치

**데스크톱** — [Releases](https://github.com/ijry/YoYoCode/releases/latest)에서 macOS, Windows, Linux용 설치 프로그램을 내려받은 뒤 [설치](https://ijry.github.io/yoyocode-docs/getting-started/installation) 안내를 따르세요.

**서버** — YoYoCode를 헤드리스로 실행하고 어떤 브라우저에서든 접속합니다. Linux 또는 macOS:

```bash
curl -fsSL https://raw.githubusercontent.com/ijry/YoYoCode/main/install.sh | bash
CODEG_STATIC_DIR=/usr/local/share/codeg/web yoyocode-server
```

Windows(PowerShell):

```powershell
irm https://raw.githubusercontent.com/ijry/YoYoCode/main/install.ps1 | iex
$env:CODEG_STATIC_DIR="$env:LOCALAPPDATA\yoyocode-server\web"; yoyocode-server
```

**Docker** — 같은 서버를, 컨테이너 하나로:

```bash
docker run -d -p 18989:18989 -v codeg-data:/data ghcr.io/ijry/YoYoCode:latest
```

어느 쪽이든 브라우저에서 `http://<host>:18989`을 열고, 서버가 시작할 때 출력하는 액세스 토큰을 입력하세요(컨테이너는 `docker logs`로 확인합니다). `CODEG_TOKEN`으로 직접 정할 수도 있습니다.

**모바일** — 모바일 앱은 [getmcode.lingyun.net](https://getmcode.lingyun.net)에서 받고, 데스크톱 앱의 **웹 서비스**나 자신의 `yoyocode-server`를 지정하세요: URL과 토큰이면 끝입니다. 페어링 단계는 [getmcode.lingyun.net](https://getmcode.lingyun.net)을 참고하세요.

Compose, 사전 빌드 바이너리, 소스 빌드, 제자리 업데이트는 [배포](https://ijry.github.io/yoyocode-docs/getting-started/deployment)에서, 환경 변수는 [설정](https://ijry.github.io/yoyocode-docs/getting-started/configuration)에서 다룹니다.

## 🤝 기여하기

이슈와 풀 리퀘스트를 환영합니다. YoYoCode를 직접 빌드하려면 [개발](https://ijry.github.io/yoyocode-docs/reference/development)과 [아키텍처](https://ijry.github.io/yoyocode-docs/reference/architecture)부터 살펴보세요.

<a href="https://github.com/ijry/YoYoCode/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=ijry/YoYoCode" alt="YoYoCode 기여자" />
</a>

## ⭐ 스타 히스토리

<a href="https://www.star-history.com/?repos=ijry%2FYoYoCode&type=date&releases=&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&legend=bottom-right" />
   <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&legend=bottom-right" />
 </picture>
</a>

## 🙏 감사의 말

- [Agent Client Protocol](https://agentclientprotocol.com) — YoYoCode가 지원하는 모든 에이전트에 연결할 수 있게 해주는 토대
- [Superpowers](https://github.com/obra/superpowers) — YoYoCode의 전문가 스킬 모듈을 지원하는 프로젝트
- [OfficeCLI](https://github.com/iOfficeAI/OfficeCLI) — YoYoCode의 Office 문서 워크플로우를 지원하는 프로젝트
- [scientific-agent-skills](https://github.com/K-Dense-AI/scientific-agent-skills) — YoYoCode의 과학 연구 스킬을 지원하는 프로젝트 (MIT 라이선스 서브셋)
- [json-render](https://github.com/vercel-labs/json-render) — YoYoCode의 UI 렌더링(카드, 표, 차트)을 지원하는 프로젝트
- [cua-driver](https://github.com/trycua/cua) — YoYoCode의 컴퓨터 사용을 지원하는 프로젝트

## 📜 라이선스

Apache-2.0. [LICENSE](../../LICENSE)를 참고하세요.
