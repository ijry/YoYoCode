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
  <sub><a href="./README.en.md">English</a> · <a href="../../README.md">简体中文</a> · <a href="./README.zh-TW.md">繁體中文</a> · <a href="./README.ja.md">日本語</a> · <a href="./README.ko.md">한국어</a> · <a href="./README.es.md">Español</a> · <strong>Deutsch</strong> · <a href="./README.fr.md">Français</a> · <a href="./README.pt.md">Português</a> · <a href="./README.ar.md">العربية</a></sub>
</p>

<p align="center">
  <strong>Der Multi-Agent-Coding-Workspace.</strong><br/>
  Führe jeden KI-Coding-Agenten an einem Ort aus — und lass sie zusammenarbeiten.
</p>

<h3 align="center"><a href="https://github.com/ijry/YoYoCode/releases/latest"><ins>YoYoCode herunterladen</ins></a> · <a href="https://ijry.github.io/yoyocode-docs"><ins>Dokumentation</ins></a> · <a href="https://getmcode.lingyun.net"><ins>App · getmcode.lingyun.net</ins></a></h3>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/workspace-dark.png" />
    <img src="../images/workspace-light.png" alt="Der YoYoCode-Workspace: eine Unterhaltung mit einem Agenten, daneben seine Live-Diffs und die Dateien des Projekts" width="960" />
  </picture>
</p>

<table>
  <tr>
    <td width="50%" valign="top">🧩 <strong>Eine Oberfläche für alle Agenten</strong><br/>Zwanzig Agenten sind eingebaut, und jeder ACP-Agent kann dazukommen — alle dargestellt als dieselbe strukturierte Unterhaltung, nicht als Terminal.</td>
    <td width="50%" valign="top">🔎 <strong>Sitzungen zum Mitnehmen</strong><br/>Importiere, durchsuche und setze die Historie fort, die jeder Agent auf der Festplatte ablegt, und übergib sie dann an einen anderen Agenten.</td>
  </tr>
  <tr>
    <td width="50%" valign="top">🤝 <strong>Agenten, die zusammenarbeiten</strong><br/>Delegiere agentenübergreifend mit einem <code>@</code>, oder stell To-dos in die Warteschlange, die unbeaufsichtigt in ihren eigenen Worktrees laufen.</td>
    <td width="50%" valign="top">🌍 <strong>Wo immer du arbeitest</strong><br/>Desktop-App, selbst gehosteter Server oder Docker, iPhone, iPad und Android — und Telegram, Lark oder WeChat.</td>
  </tr>
</table>

## 🆚 Gegenüber Codeg (Upstream)

[YoYoCode](https://github.com/ijry/YoYoCode) ist ein Fork von [spacering-net/codeg](https://github.com/spacering-net/codeg). Alles, was das Original kann, ist enthalten — zusätzlich gibt es:

| Funktion | Was es bringt |
|---|---|
| **📬 Eine persistente, vom Backend verwaltete Nachrichtenwarteschlange** | Das Rust-Backend übernimmt das vollständige Einreihen und Zustellen: atomare Reservierung mit Zustellbestätigung, Schutz gegen Wiederbelebung veralteter Speicherstände sowie Trigger beim Start / alle 30 Sekunden / bei Statusänderung einer Runde. Ohne geöffnetes Fenster oder Verbindung öffnet und verbindet es eine Sitzung selbstständig, damit eingereihte Arbeit unbeaufsichtigt läuft. |
| **⏸️ Beim Stopp halten, nach Fehlern fortsetzen** | Manuelles Stoppen einer Runde hält die wartenden Nachrichten zurück, statt sie in die nächste Runde laufen zu lassen; eine fehlgeschlagene Runde pausiert an einem persistierten Wiederherstellungspunkt und wird im selben Kontext fortgesetzt — spätere Nachrichten werden erst nach echtem Erfolg freigegeben. |
| **⏰ Geplantes Senden von Sitzungsnachrichten** | Stelle eine Uhrzeit ein und die Nachricht wird automatisch gesendet, mit Presets für 30 Minuten / 2 Stunden. Ideal für unbeaufsichtigtes Senden direkt nach einem Kontingent-Reset — eine geplante Nachricht wartet auf ihren Termin, ohne andere Einträge zu blockieren. |
| **🌐 Öffentlicher Zugriff mit Tailscale Funnel** | Veröffentliche deinen Web-Dienst mit einem Klick unter einer öffentlichen HTTPS-Adresse — inklusive Anmeldung und Autorisierung, Gerätefreigabe und DNS-Unterscheidung sowie Aufräumen eigener Zuordnungen. Die **MCode v2**-Pairing-QR-Codes folgen der aktuellen Adresse und enthalten den Zugriffstoken. |
| **📷 Ein ausgereiftes Screenshot-Werkzeug** | Friere den Bildschirm ein und wähle aus sichtbaren Fenstern in Stapelreihenfolge mit Hover-Vorschau oder ziehe einen freien Bereich. Danach verschieben, skalieren, annotieren, anheften, speichern oder kopieren. Unter macOS nutzt ein kurzlebiger authentifizierter Helper nativ ScreenCaptureKit. |
| **🧠 Modellwechsel und ZCode-Anbieter** | Modellwechsel innerhalb einer Sitzung werden persistent gespeichert und im Verlauf angezeigt; in den ZCode-Einstellungen gibt es ein Anbieter-Dropdown, das `ZCODE_PROVIDER` auf ein bestimmtes Konto festlegt. |
| **📚 Comic-Workbench** | Verbesserter Erstellungsablauf für die Comic-Workbench. |

Die vollständige Liste der Fork-Änderungen und wie sie dem Upstream folgen, findest du in [PLUS-PATCHES.md](../../docs/PLUS-PATCHES.md).

## ✨ Funktionen

<table>
<tr>
<td width="50%" valign="middle">

### Persönliche Assistenten

Assistenten mit eigener Persona und eigenem Gedächtnis. Chatte mit ihnen oder erwähne sie per `@` in jeder Unterhaltung; sie verteilen Arbeit und begleiten sie bis zum PR.

[Doku →](https://docs.codeg.app/guide/assistants) · [Einstellungen →](https://docs.codeg.app/guide/assistant-preferences)

</td>
<td width="50%" valign="middle">

- **Verteilen Arbeit** und prüfen die Ergebnisse
- **Beobachten Pull Requests** und geben Review-Feedback weiter
- **Beantworten Fragen** der Agenten für dich
- **Halten dich auf dem Laufenden** mit einem Morgenbriefing

</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Eine Oberfläche für alle Agenten

20 integrierte und beliebige ACP-Agenten: ein Chat mit Tool-Karten, Live-Diffs und interaktiven Antworten.

[Doku →](https://ijry.github.io/yoyocode-docs/guide/supported-agents) · [Eigene Agenten →](https://ijry.github.io/yoyocode-docs/guide/custom-agents) · [UI-Rendering →](https://ijry.github.io/yoyocode-docs/guide/skills#cards-tables-and-charts-in-replies)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/agents-dark.gif" />
  <img src="../images/features/agents-light.gif" alt="Eine Oberfläche für alle Agenten" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Jede Sitzung durchsuchbar

Verläufe importieren, durchsuchen und fortsetzen. Mit `@` teilen und mit Tags ordnen.

[Doku →](https://ijry.github.io/yoyocode-docs/guide/aggregation) · [Tags →](https://ijry.github.io/yoyocode-docs/guide/workspace#tag-conversations)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/sessions-dark.gif" />
  <img src="../images/features/sessions-light.gif" alt="Jede Sitzung durchsuchbar" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Multi-Agent-Zusammenarbeit

Mit `@` Aufgaben delegieren. Agenten arbeiten parallel und melden ihren Fortschritt direkt im Chat.

[Doku →](https://ijry.github.io/yoyocode-docs/guide/multi-agent)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/multi-agent-dark.gif" />
  <img src="../images/features/multi-agent-light.gif" alt="Multi-Agent-Zusammenarbeit" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### To-dos, die unbeaufsichtigt laufen

Aufgaben sofort oder geplant in eigenen Worktrees ausführen. Du prüfst und bestätigst die Änderungen.

[Doku →](https://ijry.github.io/yoyocode-docs/guide/tasks) · [Automatische Verarbeitung →](https://ijry.github.io/yoyocode-docs/guide/repository#let-it-pick-items-up-by-itself)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/todos-dark.gif" />
  <img src="../images/features/todos-light.gif" alt="To-dos, die unbeaufsichtigt laufen" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Unendlicher Canvas

Chats, Dateien, Terminals und Notizen auf einem endlosen Board anordnen. Alle Agenten im Blick.

[Doku →](https://ijry.github.io/yoyocode-docs/guide/canvas)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/canvas-dark.gif" />
  <img src="../images/features/canvas-light.gif" alt="Unendlicher Canvas" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Desktop, Server, Mobil & Chat

Desktop, Server, Docker oder mobil: Nutze deine Agenten auch über Telegram, Lark und WeChat.

[Doku →](https://ijry.github.io/yoyocode-docs/getting-started/deployment) · [Remote-Arbeitsbereiche →](https://ijry.github.io/yoyocode-docs/guide/workspace#desktop-and-browser) · [getmcode.lingyun.net →](https://getmcode.lingyun.net) · [Chat-Kanäle →](https://ijry.github.io/yoyocode-docs/guide/chat-channels)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/anywhere-dark.gif" />
  <img src="../images/features/anywhere-light.gif" alt="Desktop, Server, Mobil & Chat" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Office-Dokumente & Forschung

Office-Dateien mit Live-Vorschau erstellen und PDFs ansehen. Forschungsskills für jeden Agenten.

[Doku →](https://ijry.github.io/yoyocode-docs/guide/office) · [Forschung →](https://ijry.github.io/yoyocode-docs/guide/research)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/office-dark.gif" />
  <img src="../images/features/office-light.gif" alt="Office-Dokumente & Forschung" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Browser- & Computernutzung

Seiten und Fehler im Desktop-Browser teilen. Computer Use (Vorschau) steuert freigegebene Fenster.

[Doku →](https://ijry.github.io/yoyocode-docs/guide/browser) · [Computernutzung →](https://ijry.github.io/yoyocode-docs/guide/computer-use)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/browser-dark.gif" />
  <img src="../images/features/browser-light.gif" alt="Browser- & Computernutzung" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Kommandozeile & CI

`yoyo-cli` verbindet Skripte und CI mit einem laufenden YoYoCode und liefert Antworten oder JSON-Ereignisse.

[Doku →](https://ijry.github.io/yoyocode-docs/guide/command-line)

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

### Erweiterungen

Füge Codeg Panels, Befehle, Themes und Hooks hinzu oder gib Agenten neue Werkzeuge. Installierbar aus dem Erweiterungscenter, von npm oder GitHub.

[Doku →](https://docs.codeg.app/guide/extensions) · [Selbst schreiben →](https://docs.codeg.app/reference/extensions/) · [Von einem Agenten schreiben lassen →](https://docs.codeg.app/reference/extensions/#let-an-agent-write-it)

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

**Außerdem mit an Bord:**

- **[Der komplette Engineering-Loop](https://ijry.github.io/yoyocode-docs/guide/workspace)** — Code-Editor, Live-Diffs, [Git & Worktrees](https://ijry.github.io/yoyocode-docs/guide/git), Drei-Fenster-Merge-Editor, Terminals und geteilte Ansichten
- **[Repository-Panel](https://ijry.github.io/yoyocode-docs/guide/repository)** — Issues, Pull Requests, Checks und Merges für GitHub, GitLab, Gitea und Forgejo; aus jedem Issue oder PR kann ein To-do werden
- **[Automatisierungen](https://ijry.github.io/yoyocode-docs/guide/automations)** — einen konfigurierten Composer speichern und headless ausführen, nach Cron-Zeitplan oder bei Bedarf
- **[Token-Nutzung](https://ijry.github.io/yoyocode-docs/guide/token-usage)** — Verläufe, Cache-Trefferquote, eine Aktivitäts-Heatmap, Nutzung nach Ordner, Agent, Modell und Sitzung und was das zu API-Listenpreisen kosten würde
- **[Verzweigen & Nachsteuern](https://ijry.github.io/yoyocode-docs/guide/workspace#follow-along-%E2%80%94-the-conversation)** — bei Agenten, die das unterstützen, eine Unterhaltung ab einer abgeschlossenen Antwort verzweigen oder eine Nachricht in einen noch laufenden Turn schicken
- **[Skills](https://ijry.github.io/yoyocode-docs/guide/skills) & [MCP](https://ijry.github.io/yoyocode-docs/guide/mcp)** — Skill-Pakete pro Agent, ein lokaler MCP-Scan sowie Suche und Installation aus der Registry
- **[Projekt-Boot](https://ijry.github.io/yoyocode-docs/guide/project-boot)** — ein neues Projekt visuell aufsetzen, mit Live-Vorschau
- **[Benachrichtigungen](https://ijry.github.io/yoyocode-docs/reference/settings/general#desktop-notifications)** — Desktop-Benachrichtigungen, Töne und eine blinkende Taskleisten-Schaltfläche oder ein hüpfendes Dock-Symbol, wenn ein Turn endet oder ein Agent dich braucht
- **[Mach es zu deinem](https://ijry.github.io/yoyocode-docs/reference/settings/appearance)** — zwölf Themes, die du Token für Token umfärben kannst, Hintergrundbilder, Eckenradius, Chat-Breite, eigenes CSS und ein Desktop-Pet — in jeder der zehn Oberflächensprachen
- **[Sicherung & Synchronisierung](https://ijry.github.io/yoyocode-docs/reference/settings/system#backup-restore)** — verschlüsselte Sicherungen sowie Konfigurationssynchronisierung zwischen Rechnern über eine Datei oder deinen eigenen WebDAV-Server
- **[URL-Schema](../../docs/url-scheme.md)** — `yoyocode://session/<id>` öffnet eine Unterhaltung aus einer anderen App heraus (Desktop)
- **Und noch mehr** — fast jede Version bringt etwas Neues; die vollständige Liste steht in den [Versionshinweisen](https://github.com/ijry/YoYoCode/releases)

## 🤖 Unterstützte Agenten

YoYoCode spricht mit jedem Agenten über das [Agent Client Protocol](https://agentclientprotocol.com), sodass jeder dieselbe strukturierte Oberfläche bekommt. Zwanzig sind eingebaut, und die meisten davon installiert, fixiert und aktualisiert YoYoCode für dich:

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
  <a href="https://ijry.github.io/yoyocode-docs/guide/custom-agents"><kbd>+ jeder ACP-Agent</kbd></a>
</p>

Nicht dabei? Wähle einen beliebigen Agenten aus der öffentlichen ACP-Registry oder füge sein Distribution-JSON ein — YoYoCode installiert ihn, prüft, ob er startet, und behandelt ihn wie einen eingebauten. Laufzeit-Anforderungen und wo jeder Agent seine Sitzungen ablegt: [Unterstützte Agenten](https://ijry.github.io/yoyocode-docs/guide/supported-agents).

## 📦 Installation

**Desktop** — Installer für macOS, Windows und Linux liegen unter [Releases](https://github.com/ijry/YoYoCode/releases/latest); die Einrichtungsschritte stehen unter [Installation](https://ijry.github.io/yoyocode-docs/getting-started/installation).

**Server** — YoYoCode headless betreiben und aus jedem Browser erreichen. Unter Linux oder macOS:

```bash
curl -fsSL https://raw.githubusercontent.com/ijry/YoYoCode/main/install.sh | bash
CODEG_STATIC_DIR=/usr/local/share/codeg/web yoyocode-server
```

Unter Windows, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/ijry/YoYoCode/main/install.ps1 | iex
$env:CODEG_STATIC_DIR="$env:LOCALAPPDATA\yoyocode-server\web"; yoyocode-server
```

**Docker** — derselbe Server, in einem Container:

```bash
docker run -d -p 18989:18989 -v codeg-data:/data ghcr.io/ijry/YoYoCode:latest
```

In beiden Fällen öffnest du `http://<host>:18989` im Browser und gibst das Zugriffstoken ein, das der Server beim Start ausgibt (beim Container zeigt `docker logs` das Token an), oder du legst mit `CODEG_TOKEN` dein eigenes fest.

**Mobil** — hol dir die mobile App auf [getmcode.lingyun.net](https://getmcode.lingyun.net) und richte sie auf den **Webdienst** deiner Desktop-App oder auf deinen eigenen `yoyocode-server`: URL, Token, fertig. Die Kopplungsschritte stehen in [getmcode.lingyun.net](https://getmcode.lingyun.net).

Compose, vorgebaute Binaries, Builds aus dem Quellcode und In-place-Updates stehen unter [Deployment](https://ijry.github.io/yoyocode-docs/getting-started/deployment); Umgebungsvariablen unter [Konfiguration](https://ijry.github.io/yoyocode-docs/getting-started/configuration).

## 🤝 Mitwirken

Issues und Pull Requests sind willkommen. Wenn du YoYoCode selbst bauen willst, beginne mit [Entwicklung](https://ijry.github.io/yoyocode-docs/reference/development) und [Architektur](https://ijry.github.io/yoyocode-docs/reference/architecture).

<a href="https://github.com/ijry/YoYoCode/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=ijry/YoYoCode" alt="YoYoCode-Mitwirkende" />
</a>

## ⭐ Star-Verlauf

<a href="https://www.star-history.com/?repos=ijry%2FYoYoCode&type=date&releases=&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&legend=bottom-right" />
   <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&legend=bottom-right" />
 </picture>
</a>

## 🙏 Danksagungen

- [Agent Client Protocol](https://agentclientprotocol.com) — die Grundlage, auf der YoYoCode sich mit jedem unterstützten Agenten verbindet
- [Superpowers](https://github.com/obra/superpowers) — unterstützt das Experten-Skills-Modul von YoYoCode
- [OfficeCLI](https://github.com/iOfficeAI/OfficeCLI) — unterstützt den Office-Dokument-Workflow von YoYoCode
- [scientific-agent-skills](https://github.com/K-Dense-AI/scientific-agent-skills) — unterstützt die wissenschaftlichen Forschungs-Skills von YoYoCode (MIT-lizenzierte Teilmenge)
- [json-render](https://github.com/vercel-labs/json-render) — unterstützt die Karten, Tabellen und Diagramme des UI-Renderings von YoYoCode
- [cua-driver](https://github.com/trycua/cua) — unterstützt die Computernutzung von YoYoCode

## 📜 Lizenz

Apache-2.0. Siehe [LICENSE](../../LICENSE).
