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
  <sub><a href="./README.en.md">English</a> · <a href="../../README.md">简体中文</a> · <a href="./README.zh-TW.md">繁體中文</a> · <a href="./README.ja.md">日本語</a> · <a href="./README.ko.md">한국어</a> · <strong>Español</strong> · <a href="./README.de.md">Deutsch</a> · <a href="./README.fr.md">Français</a> · <a href="./README.pt.md">Português</a> · <a href="./README.ar.md">العربية</a></sub>
</p>

<p align="center">
  <strong>El espacio de trabajo de programación multiagente.</strong><br/>
  Ejecuta todos los agentes de programación con IA en un mismo lugar y deja que trabajen juntos.
</p>

<h3 align="center"><a href="https://github.com/ijry/YoYoCode/releases/latest"><ins>Descargar YoYoCode</ins></a> · <a href="https://ijry.github.io/yoyocode-docs"><ins>Documentación</ins></a> · <a href="https://getmcode.lingyun.net"><ins>App · getmcode.lingyun.net</ins></a></h3>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/workspace-dark.png" />
    <img src="../images/workspace-light.png" alt="El espacio de trabajo de YoYoCode: una conversación con un agente junto a sus diffs en vivo y los archivos del proyecto" width="960" />
  </picture>
</p>

<table>
  <tr>
    <td width="50%" valign="top">🧩 <strong>Una interfaz para todos los agentes</strong><br/>Veinte agentes integrados, y cualquier agente compatible con ACP puede sumarse: todos se presentan como la misma conversación estructurada, no como una terminal.</td>
    <td width="50%" valign="top">🔎 <strong>Sesiones que viajan</strong><br/>Importa, busca y retoma el historial que cada agente guarda en disco, y luego pásaselo a otro agente.</td>
  </tr>
  <tr>
    <td width="50%" valign="top">🤝 <strong>Agentes que trabajan juntos</strong><br/>Delega en otros agentes con una <code>@</code> o pon en cola tareas pendientes que se ejecutan sin supervisión en sus propios worktrees.</td>
    <td width="50%" valign="top">🌍 <strong>Allí donde trabajes</strong><br/>App de escritorio, servidor autoalojado o Docker, iPhone, iPad y Android, además de Telegram, Lark o WeChat.</td>
  </tr>
</table>

## 🆚 Frente a Codeg (proyecto original)

[YoYoCode](https://github.com/ijry/YoYoCode) es un fork de [spacering-net/codeg](https://github.com/spacering-net/codeg). Todo lo que hace el original está aquí, y además añade:

| Función | Qué aporta |
|---|---|
| **📬 Una cola de mensajes persistente gestionada por el backend** | El backend Rust gestiona por completo la reclamación y entrega de los mensajes en cola: reclamación atómica con confirmación de entrega, protección contra la resurrección de guardados obsoletos y disparadores de inicio / escaneo cada 30 s / cambio de estado del turno. Abre una sesión y se reconecta por sí mismo cuando no hay ventana ni conexión, para que el trabajo en cola siga sin supervisión. |
| **⏸️ Retener al detener, reanudar tras errores** | Detener un turno manualmente retiene los mensajes en cola en lugar de dejarlos desbordarse al siguiente; un turno fallido se pausa en un punto de recuperación persistido y se reanuda en el mismo contexto, liberando los mensajes posteriores solo tras un éxito real. |
| **⏰ Envío programado de mensajes de sesión** | Fija una hora y el mensaje se envía solo, con preset de 30 minutos / 2 horas. Ideal para envío desatendido justo después de un restablecimiento de cuota: un mensaje programado espera su hora sin bloquear el resto de la cola. |
| **🌐 Acceso público con Tailscale Funnel** | Publica tu servicio Web en una dirección HTTPS pública con un clic: inicio de sesión y autorización, aprobación de dispositivos y distinción de problemas de DNS, y limpieza de sus propias asignaciones. Los códigos QR de emparejamiento **MCode v2** siguen la dirección actual y llevan el token de acceso. |
| **📷 Una herramienta de capturas completa** | Congela la pantalla y elige entre las ventanas visibles en orden de apilamiento con vista previa al pasar el ratón, o arrastra una región libre. Después puedes mover, redimensionar, anotar, fijar, guardar o copiar la captura. En macOS, un ayudante efímero autenticado captura de forma nativa con ScreenCaptureKit. |
| **🧠 Cambio de modelo y proveedores ZCode** | Los cambios de modelo dentro de una sesión se persisten y se muestran en el historial; los ajustes de ZCode añaden un desplegable de proveedor que fija `ZCODE_PROVIDER` a una cuenta concreta. |
| **📚 Taller de cómics** | Flujo de creación mejorado para el taller de cómics. |

Para la lista completa de cambios del fork y cómo siguen al original, consulta [PLUS-PATCHES.md](../../docs/PLUS-PATCHES.md).

## ✨ Características

<table>
<tr>
<td width="50%" valign="middle">

### Asistentes personales

Asistentes con su propia personalidad y memoria. Chatea con ellos o menciónalos con `@` en cualquier conversación; reparten trabajo y lo siguen hasta el PR.

[Documentación →](https://docs.codeg.app/guide/assistants) · [Preferencias →](https://docs.codeg.app/guide/assistant-preferences)

</td>
<td width="50%" valign="middle">

- **Reparten trabajo** y revisan los resultados
- **Vigilan los pull requests** y transmiten las revisiones
- **Responden por ti** a las preguntas de los agentes
- **Te mantienen al día** con un resumen matutino

</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Una interfaz para todos los agentes

20 agentes y cualquier agente ACP, con tarjetas de herramientas, diffs y respuestas interactivas.

[Documentación →](https://ijry.github.io/yoyocode-docs/guide/supported-agents) · [Agentes personalizados →](https://ijry.github.io/yoyocode-docs/guide/custom-agents) · [Renderizado de UI →](https://ijry.github.io/yoyocode-docs/guide/skills#cards-tables-and-charts-in-replies)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/agents-dark.gif" />
  <img src="../images/features/agents-light.gif" alt="Una interfaz para todos los agentes" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Cada sesión, al alcance de una búsqueda

Importa, busca y retoma sesiones. Compártelas con otros agentes usando `@` y organízalas con etiquetas.

[Documentación →](https://ijry.github.io/yoyocode-docs/guide/aggregation) · [Etiquetas →](https://ijry.github.io/yoyocode-docs/guide/workspace#tag-conversations)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/sessions-dark.gif" />
  <img src="../images/features/sessions-light.gif" alt="Cada sesión, al alcance de una búsqueda" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Colaboración multiagente

Delega con `@`. Los agentes trabajan en paralelo y muestran su progreso en tu conversación.

[Documentación →](https://ijry.github.io/yoyocode-docs/guide/multi-agent)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/multi-agent-dark.gif" />
  <img src="../images/features/multi-agent-light.gif" alt="Colaboración multiagente" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Tareas pendientes que se ejecutan sin supervisión

Programa tareas en worktrees propios. Los agentes hacen el trabajo; tú revisas y apruebas los cambios.

[Documentación →](https://ijry.github.io/yoyocode-docs/guide/tasks) · [Procesamiento automático →](https://ijry.github.io/yoyocode-docs/guide/repository#let-it-pick-items-up-by-itself)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/todos-dark.gif" />
  <img src="../images/features/todos-light.gif" alt="Tareas pendientes que se ejecutan sin supervisión" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Lienzo infinito

Organiza chats, archivos, terminales y notas en un lienzo infinito. Todos tus agentes a la vista.

[Documentación →](https://ijry.github.io/yoyocode-docs/guide/canvas)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/canvas-dark.gif" />
  <img src="../images/features/canvas-light.gif" alt="Lienzo infinito" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Escritorio, servidor, móvil y chat

Escritorio, servidor, Docker o móvil. Habla con tus agentes también por Telegram, Lark y WeChat.

[Documentación →](https://ijry.github.io/yoyocode-docs/getting-started/deployment) · [Espacios de trabajo remotos →](https://ijry.github.io/yoyocode-docs/guide/workspace#desktop-and-browser) · [getmcode.lingyun.net →](https://getmcode.lingyun.net) · [Canales de chat →](https://ijry.github.io/yoyocode-docs/guide/chat-channels)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/anywhere-dark.gif" />
  <img src="../images/features/anywhere-light.gif" alt="Escritorio, servidor, móvil y chat" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Documentos de Office e investigación

Crea archivos Office con vista previa y abre PDF. Las skills de investigación funcionan con cualquier agente.

[Documentación →](https://ijry.github.io/yoyocode-docs/guide/office) · [Investigación →](https://ijry.github.io/yoyocode-docs/guide/research)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/office-dark.gif" />
  <img src="../images/features/office-light.gif" alt="Documentos de Office e investigación" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Navegador y Uso del ordenador

Comparte páginas y errores del navegador de escritorio. Uso del ordenador (preliminar) opera ventanas compartidas.

[Documentación →](https://ijry.github.io/yoyocode-docs/guide/browser) · [Uso del ordenador →](https://ijry.github.io/yoyocode-docs/guide/computer-use)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/browser-dark.gif" />
  <img src="../images/features/browser-light.gif" alt="Navegador y Uso del ordenador" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Línea de comandos y CI

`yoyo-cli` conecta scripts y CI con un YoYoCode en marcha y emite respuestas o eventos JSON.

[Documentación →](https://ijry.github.io/yoyocode-docs/guide/command-line)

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

### Extensiones

Añade paneles, comandos, temas y hooks a Codeg, o da nuevas herramientas a los agentes. Instálalas desde el centro de extensiones, npm o GitHub.

[Documentación →](https://docs.codeg.app/guide/extensions) · [Escribir una →](https://docs.codeg.app/reference/extensions/) · [Que la escriba un agente →](https://docs.codeg.app/reference/extensions/#let-an-agent-write-it)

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

**También incluye:**

- **[El ciclo de ingeniería completo](https://ijry.github.io/yoyocode-docs/guide/workspace)** — editor de código, diffs en vivo, [Git y worktrees](https://ijry.github.io/yoyocode-docs/guide/git), editor de fusión de tres paneles, terminales y vistas divididas
- **[Panel del repositorio](https://ijry.github.io/yoyocode-docs/guide/repository)** — incidencias, pull requests, comprobaciones y fusiones de GitHub, GitLab, Gitea y Forgejo; cualquier incidencia o PR puede convertirse en una tarea pendiente
- **[Automatizaciones](https://ijry.github.io/yoyocode-docs/guide/automations)** — guarda un compositor ya configurado y ejecútalo sin interfaz, con una programación cron o bajo demanda
- **[Uso de tokens](https://ijry.github.io/yoyocode-docs/guide/token-usage)** — tendencias, tasa de aciertos de caché, un mapa de calor de actividad, el uso por carpeta, agente, modelo y sesión, y lo que costaría a precios de lista de la API
- **[Bifurcar y reconducir](https://ijry.github.io/yoyocode-docs/guide/workspace#follow-along-%E2%80%94-the-conversation)** — en los agentes que lo admiten, bifurca una conversación desde una respuesta terminada o inserta un mensaje en un turno que sigue en curso
- **[Habilidades](https://ijry.github.io/yoyocode-docs/guide/skills) y [MCP](https://ijry.github.io/yoyocode-docs/guide/mcp)** — paquetes de habilidades por agente, un escaneo de servidores MCP locales y búsqueda e instalación desde el registro
- **[Inicializador de proyecto](https://ijry.github.io/yoyocode-docs/guide/project-boot)** — genera la estructura inicial de un proyecto nuevo de forma visual, con vista previa en vivo
- **[Notificaciones](https://ijry.github.io/yoyocode-docs/reference/settings/general#desktop-notifications)** — notificaciones de escritorio, sonidos y un botón de la barra de tareas que parpadea o un icono del Dock que rebota cuando termina un turno o un agente te necesita
- **[Hazlo tuyo](https://ijry.github.io/yoyocode-docs/reference/settings/appearance)** — doce temas que puedes recolorear token a token, fondos de pantalla, radio de las esquinas, ancho del chat, CSS personalizado y una mascota de escritorio, con la interfaz en cualquiera de sus diez idiomas
- **[Copia de seguridad y sincronización](https://ijry.github.io/yoyocode-docs/reference/settings/system#backup-restore)** — copias de seguridad cifradas y sincronización de la configuración entre máquinas mediante un archivo o tu propio servidor WebDAV
- **[Esquema de URL](../../docs/url-scheme.md)** — `yoyocode://session/<id>` abre una conversación desde otra app (escritorio)
- **Y más** — casi todas las versiones añaden algo; las [notas de versión](https://github.com/ijry/YoYoCode/releases) recogen la lista completa

## 🤖 Agentes compatibles

YoYoCode se comunica con cada agente mediante el [Agent Client Protocol](https://agentclientprotocol.com), así que todos reciben la misma interfaz estructurada. Veinte vienen integrados, y YoYoCode instala, fija la versión y actualiza la mayoría de ellos por ti:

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
  <a href="https://ijry.github.io/yoyocode-docs/guide/custom-agents"><kbd>+ cualquier agente ACP</kbd></a>
</p>

¿No está en la lista? Elige cualquier agente del registro público de ACP o pega su JSON de distribución: YoYoCode lo instala, comprueba que puede arrancar y lo trata como uno integrado. Los requisitos de ejecución de cada agente y dónde guarda sus sesiones están en [Agentes compatibles](https://ijry.github.io/yoyocode-docs/guide/supported-agents).

## 📦 Instalación

**Escritorio** — los instaladores para macOS, Windows y Linux están en [Releases](https://github.com/ijry/YoYoCode/releases/latest); los pasos de puesta en marcha, en [Instalación](https://ijry.github.io/yoyocode-docs/getting-started/installation).

**Servidor** — ejecuta YoYoCode sin interfaz y accede desde cualquier navegador. En Linux o macOS:

```bash
curl -fsSL https://raw.githubusercontent.com/ijry/YoYoCode/main/install.sh | bash
CODEG_STATIC_DIR=/usr/local/share/codeg/web yoyocode-server
```

En Windows, con PowerShell:

```powershell
irm https://raw.githubusercontent.com/ijry/YoYoCode/main/install.ps1 | iex
$env:CODEG_STATIC_DIR="$env:LOCALAPPDATA\yoyocode-server\web"; yoyocode-server
```

**Docker** — el mismo servidor, en un solo contenedor:

```bash
docker run -d -p 18989:18989 -v codeg-data:/data ghcr.io/ijry/YoYoCode:latest
```

En ambos casos, abre `http://<host>:18989` en un navegador e introduce el token de acceso que el servidor muestra al arrancar (en el contenedor, lo ves con `docker logs`), o define `CODEG_TOKEN` para elegir el tuyo.

**Móvil** — obtén la app móvil en [getmcode.lingyun.net](https://getmcode.lingyun.net) y apúntala al **servicio web** de tu app de escritorio o a tu propio `yoyocode-server`: URL, token, listo. Pasos de emparejamiento en [getmcode.lingyun.net](https://getmcode.lingyun.net).

Compose, binarios precompilados, compilación desde el código y actualizaciones in situ se cubren en [Despliegue](https://ijry.github.io/yoyocode-docs/getting-started/deployment); las variables de entorno, en [Configuración](https://ijry.github.io/yoyocode-docs/getting-started/configuration).

## 🤝 Contribuir

Las incidencias y los pull requests son bienvenidos. Para compilar YoYoCode tú mismo, empieza por [Desarrollo](https://ijry.github.io/yoyocode-docs/reference/development) y [Arquitectura](https://ijry.github.io/yoyocode-docs/reference/architecture).

<a href="https://github.com/ijry/YoYoCode/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=ijry/YoYoCode" alt="Colaboradores de YoYoCode" />
</a>

## ⭐ Historial de estrellas

<a href="https://www.star-history.com/?repos=ijry%2FYoYoCode&type=date&releases=&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&legend=bottom-right" />
   <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&legend=bottom-right" />
 </picture>
</a>

## 🙏 Agradecimientos

- [Agent Client Protocol](https://agentclientprotocol.com) — la base que permite a YoYoCode conectarse con todos los agentes que soporta
- [Superpowers](https://github.com/obra/superpowers) — impulsa el módulo de habilidades de expertos de YoYoCode
- [OfficeCLI](https://github.com/iOfficeAI/OfficeCLI) — impulsa el flujo de trabajo de documentos Office de YoYoCode
- [scientific-agent-skills](https://github.com/K-Dense-AI/scientific-agent-skills) — impulsa las habilidades de Investigación científica de YoYoCode (subconjunto con licencia MIT)
- [json-render](https://github.com/vercel-labs/json-render) — impulsa las tarjetas, tablas y gráficos del Renderizado de UI de YoYoCode
- [cua-driver](https://github.com/trycua/cua) — impulsa el Uso del ordenador de YoYoCode

## 📜 Licencia

Apache-2.0. Consulta [LICENSE](../../LICENSE).
