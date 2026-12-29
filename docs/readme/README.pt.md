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
  <sub><a href="./README.en.md">English</a> · <a href="../../README.md">简体中文</a> · <a href="./README.zh-TW.md">繁體中文</a> · <a href="./README.ja.md">日本語</a> · <a href="./README.ko.md">한국어</a> · <a href="./README.es.md">Español</a> · <a href="./README.de.md">Deutsch</a> · <a href="./README.fr.md">Français</a> · <strong>Português</strong> · <a href="./README.ar.md">العربية</a></sub>
</p>

<p align="center">
  <strong>O espaço de trabalho de programação multiagente.</strong><br/>
  Rode todos os agentes de IA para programação em um só lugar — e deixe que trabalhem juntos.
</p>

<h3 align="center"><a href="https://github.com/ijry/YoYoCode/releases/latest"><ins>Baixar o YoYoCode</ins></a> · <a href="https://ijry.github.io/yoyocode-docs"><ins>Documentação</ins></a> · <a href="https://getmcode.lingyun.net"><ins>App · getmcode.lingyun.net</ins></a></h3>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/workspace-dark.png" />
    <img src="../images/workspace-light.png" alt="O espaço de trabalho do YoYoCode: uma conversa com um agente ao lado dos diffs ao vivo que ele produz e dos arquivos do projeto" width="960" />
  </picture>
</p>

<table>
  <tr>
    <td width="50%" valign="top">🧩 <strong>Uma interface para todos os agentes</strong><br/>Vinte agentes integrados, e qualquer agente compatível com ACP pode entrar — todos exibidos como a mesma conversa estruturada, e não como um terminal.</td>
    <td width="50%" valign="top">🔎 <strong>Sessões que viajam</strong><br/>Importe, pesquise e retome o histórico que cada agente guarda em disco e depois entregue-o a outro agente.</td>
  </tr>
  <tr>
    <td width="50%" valign="top">🤝 <strong>Agentes que trabalham juntos</strong><br/>Delegue entre agentes com um <code>@</code> ou enfileire tarefas a fazer que rodam sem supervisão, cada uma na própria worktree.</td>
    <td width="50%" valign="top">🌍 <strong>Onde quer que você trabalhe</strong><br/>Aplicativo de desktop, servidor auto-hospedado ou Docker, iPhone, iPad e Android — e Telegram, Lark ou WeChat.</td>
  </tr>
</table>

## 🆚 Em relação ao Codeg (upstream)

[YoYoCode](https://github.com/ijry/YoYoCode) é um fork de [spacering-net/codeg](https://github.com/spacering-net/codeg). Tudo que o original faz está aqui, e além disso acrescenta:

| Recurso | O que acrescenta |
|---|---|
| **📬 Uma fila de mensagens persistente gerenciada pelo backend** | O backend Rust gerencia por completo a reivindicação e a entrega das mensagens na fila — reivindicação atômica com confirmação de entrega, proteção contra a ressurreição de salvamentos obsoletos e gatilhos de inicialização / varredura a cada 30 s / mudança de estado do turno. Sem janela ou conexão aberta, ele abre e reconecta uma sessão por conta própria, para que o trabalho enfileirado continue sem supervisão. |
| **⏸️ Reter ao parar, retomar após erros** | Parar um turno manualmente retém as mensagens enfileiradas em vez de deixá-las vazar para o próximo; um turno com falha pausa num ponto de recuperação persistido e retoma no mesmo contexto, liberando as mensagens seguintes só após um sucesso real. |
| **⏰ Envio agendado de mensagens de sessão** | Defina um horário e a mensagem é enviada sozinha, com predefinições de 30 min / 2 h. Ideal para envio sem supervisão logo após uma redefinição de cota — uma mensagem agendada espera o horário sem bloquear o restante da fila. |
| **🌐 Acesso público com Tailscale Funnel** | Publique seu serviço Web num endereço HTTPS público com um clique — inclui login e autorização, aprovação de dispositivos e distinção de problemas de DNS, e limpeza dos próprios mapeamentos. Os códigos QR de pareamento **MCode v2** acompanham o endereço atual e carregam o token de acesso. |
| **📷 Uma ferramenta de captura de tela completa** | Congele a tela e escolha entre as janelas visíveis em ordem de empilhamento com prévia ao passar o mouse, ou arraste uma região livre. Depois é possível mover, redimensionar, anotar, fixar, salvar ou copiar a captura. No macOS, um helper autenticado de curta duração captura nativamente com ScreenCaptureKit. |
| **🧠 Troca de modelo e provedores ZCode** | Trocas de modelo dentro de uma sessão são persistidas e exibidas no histórico; as configurações do ZCode acrescentam um seletor de provedor que fixa `ZCODE_PROVIDER` a uma conta específica. |
| **📚 Oficina de quadrinhos** | Fluxo de criação aprimorado para a oficina de quadrinhos. |

Para a lista completa das mudanças do fork e como acompanham o upstream, veja [PLUS-PATCHES.md](../../docs/PLUS-PATCHES.md).

## ✨ Recursos

<table>
<tr>
<td width="50%" valign="middle">

### Assistentes pessoais

Assistentes com persona e memória próprias. Converse com eles ou mencione-os com `@` em qualquer conversa; eles distribuem o trabalho e acompanham até o PR.

[Documentação →](https://docs.codeg.app/guide/assistants) · [Preferências →](https://docs.codeg.app/guide/assistant-preferences)

</td>
<td width="50%" valign="middle">

- **Distribuem trabalho** e conferem os resultados
- **Acompanham pull requests** e repassam o feedback de revisão
- **Respondem por você** às perguntas dos agentes
- **Mantêm você informado** com um resumo matinal

</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Uma interface para todos os agentes

20 agentes integrados e qualquer agente ACP, num chat com cartões de ferramentas, diffs e respostas interativas.

[Documentação →](https://ijry.github.io/yoyocode-docs/guide/supported-agents) · [Agentes personalizados →](https://ijry.github.io/yoyocode-docs/guide/custom-agents) · [Renderização de UI →](https://ijry.github.io/yoyocode-docs/guide/skills#cards-tables-and-charts-in-replies)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/agents-dark.gif" />
  <img src="../images/features/agents-light.gif" alt="Uma interface para todos os agentes" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Todas as sessões, pesquisáveis

Importe, pesquise e retome sessões. Compartilhe com `@` e organize com tags.

[Documentação →](https://ijry.github.io/yoyocode-docs/guide/aggregation) · [Etiquetas →](https://ijry.github.io/yoyocode-docs/guide/workspace#tag-conversations)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/sessions-dark.gif" />
  <img src="../images/features/sessions-light.gif" alt="Todas as sessões, pesquisáveis" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Colaboração multiagente

Delegue com `@`. Os agentes trabalham em paralelo e mostram o progresso na sua conversa.

[Documentação →](https://ijry.github.io/yoyocode-docs/guide/multi-agent)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/multi-agent-dark.gif" />
  <img src="../images/features/multi-agent-light.gif" alt="Colaboração multiagente" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Tarefas a fazer que rodam sem supervisão

Agende tarefas em worktrees próprios. Os agentes fazem o trabalho; você revisa e aprova as alterações.

[Documentação →](https://ijry.github.io/yoyocode-docs/guide/tasks) · [Processamento automático →](https://ijry.github.io/yoyocode-docs/guide/repository#let-it-pick-items-up-by-itself)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/todos-dark.gif" />
  <img src="../images/features/todos-light.gif" alt="Tarefas a fazer que rodam sem supervisão" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Canvas infinito

Organize chats, arquivos, terminais e notas num canvas infinito. Todos os seus agentes à vista.

[Documentação →](https://ijry.github.io/yoyocode-docs/guide/canvas)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/canvas-dark.gif" />
  <img src="../images/features/canvas-light.gif" alt="Canvas infinito" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Desktop, servidor, celular e chat

Desktop, servidor, Docker ou celular. Fale com seus agentes também pelo Telegram, Lark e WeChat.

[Documentação →](https://ijry.github.io/yoyocode-docs/getting-started/deployment) · [Espaços de trabalho remotos →](https://ijry.github.io/yoyocode-docs/guide/workspace#desktop-and-browser) · [getmcode.lingyun.net →](https://getmcode.lingyun.net) · [Canais de chat →](https://ijry.github.io/yoyocode-docs/guide/chat-channels)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/anywhere-dark.gif" />
  <img src="../images/features/anywhere-light.gif" alt="Desktop, servidor, celular e chat" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Documentos do Office e pesquisa

Crie arquivos Office com prévia ao vivo e abra PDFs. Skills de pesquisa para qualquer agente.

[Documentação →](https://ijry.github.io/yoyocode-docs/guide/office) · [Pesquisa →](https://ijry.github.io/yoyocode-docs/guide/research)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/office-dark.gif" />
  <img src="../images/features/office-light.gif" alt="Documentos do Office e pesquisa" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Uso do navegador e do computador

Compartilhe páginas e erros do navegador desktop. Uso do computador (prévia) opera janelas compartilhadas.

[Documentação →](https://ijry.github.io/yoyocode-docs/guide/browser) · [Uso do computador →](https://ijry.github.io/yoyocode-docs/guide/computer-use)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/browser-dark.gif" />
  <img src="../images/features/browser-light.gif" alt="Uso do navegador e do computador" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Linha de comando e CI

`yoyo-cli` conecta scripts e CI a um YoYoCode em execução e exibe respostas ou eventos JSON.

[Documentação →](https://ijry.github.io/yoyocode-docs/guide/command-line)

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

### Extensões

Adicione painéis, comandos, temas e hooks ao Codeg, ou dê novas ferramentas aos agentes. Instale pela central de extensões, npm ou GitHub.

[Documentação →](https://docs.codeg.app/guide/extensions) · [Escrever uma →](https://docs.codeg.app/reference/extensions/) · [Deixar um agente escrever →](https://docs.codeg.app/reference/extensions/#let-an-agent-write-it)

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

**Também vem com:**

- **[O ciclo completo de engenharia](https://ijry.github.io/yoyocode-docs/guide/workspace)** — editor de código, diffs ao vivo, [Git e worktrees](https://ijry.github.io/yoyocode-docs/guide/git), editor de merge com três painéis, terminais e telas divididas
- **[Painel do repositório](https://ijry.github.io/yoyocode-docs/guide/repository)** — issues, pull requests, verificações e merges para GitHub, GitLab, Gitea e Forgejo; qualquer issue ou PR pode virar uma tarefa a fazer
- **[Automações](https://ijry.github.io/yoyocode-docs/guide/automations)** — salve um compositor configurado e rode-o sem interface, por agendamento cron ou sob demanda
- **[Uso de tokens](https://ijry.github.io/yoyocode-docs/guide/token-usage)** — tendências, taxa de acerto de cache, um mapa de calor de atividade, uso por pasta, agente, modelo e sessão, e quanto isso custaria pelos preços de tabela da API
- **[Bifurcar e direcionar](https://ijry.github.io/yoyocode-docs/guide/workspace#follow-along-%E2%80%94-the-conversation)** — nos agentes que oferecem suporte, bifurque uma conversa a partir de uma resposta concluída ou insira uma mensagem em um turno que ainda está em andamento
- **[Skills](https://ijry.github.io/yoyocode-docs/guide/skills) e [MCP](https://ijry.github.io/yoyocode-docs/guide/mcp)** — pacotes de habilidades por agente, varredura local de MCP e busca e instalação pelo registro
- **[Inicializador de projeto](https://ijry.github.io/yoyocode-docs/guide/project-boot)** — gere a estrutura de um novo projeto visualmente, com pré-visualização ao vivo
- **[Notificações](https://ijry.github.io/yoyocode-docs/reference/settings/general#desktop-notifications)** — notificações do sistema, sons e um botão da barra de tarefas que pisca ou um ícone do Dock que pula quando um turno termina ou um agente precisa de você
- **[Do seu jeito](https://ijry.github.io/yoyocode-docs/reference/settings/appearance)** — doze temas que você pode recolorir token a token, papéis de parede, raio dos cantos, largura do chat, CSS personalizado e um pet de desktop — em qualquer um dos dez idiomas da interface
- **[Backup e sincronização](https://ijry.github.io/yoyocode-docs/reference/settings/system#backup-restore)** — backups criptografados e sincronização de configuração entre máquinas por meio de um arquivo ou do seu próprio servidor WebDAV
- **[Esquema de URL](../../docs/url-scheme.md)** — `yoyocode://session/<id>` abre uma conversa a partir de outro aplicativo (desktop)
- **E mais** — quase toda versão traz algo novo; as [notas de versão](https://github.com/ijry/YoYoCode/releases) são a lista completa

## 🤖 Agentes suportados

O YoYoCode conversa com todos os agentes pelo [Agent Client Protocol](https://agentclientprotocol.com), então cada um ganha a mesma interface estruturada. Vinte já vêm integrados, e o YoYoCode instala, fixa a versão e atualiza a maioria deles por você:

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
  <a href="https://ijry.github.io/yoyocode-docs/guide/custom-agents"><kbd>+ qualquer agente ACP</kbd></a>
</p>

Não está na lista? Escolha qualquer agente no registro público do ACP ou cole o JSON de distribuição dele — o YoYoCode o instala, verifica se ele consegue iniciar e o trata como um agente integrado. Requisitos de execução e onde cada agente guarda as sessões: [Agentes suportados](https://ijry.github.io/yoyocode-docs/guide/supported-agents).

## 📦 Instalação

**Desktop** — os instaladores para macOS, Windows e Linux estão em [Releases](https://github.com/ijry/YoYoCode/releases/latest); o passo a passo está em [Instalação](https://ijry.github.io/yoyocode-docs/getting-started/installation).

**Servidor** — rode o YoYoCode sem interface e acesse de qualquer navegador. No Linux ou macOS:

```bash
curl -fsSL https://raw.githubusercontent.com/ijry/YoYoCode/main/install.sh | bash
CODEG_STATIC_DIR=/usr/local/share/codeg/web yoyocode-server
```

No Windows, no PowerShell:

```powershell
irm https://raw.githubusercontent.com/ijry/YoYoCode/main/install.ps1 | iex
$env:CODEG_STATIC_DIR="$env:LOCALAPPDATA\yoyocode-server\web"; yoyocode-server
```

**Docker** — o mesmo servidor, em um contêiner:

```bash
docker run -d -p 18989:18989 -v codeg-data:/data ghcr.io/ijry/YoYoCode:latest
```

Nos dois casos, abra `http://<host>:18989` no navegador e informe o token de acesso que o servidor exibe ao iniciar (no contêiner, veja com `docker logs`), ou defina `CODEG_TOKEN` para escolher o seu.

**Celular e tablet** — obtenha o app móvel em [getmcode.lingyun.net](https://getmcode.lingyun.net) e aponte para o **serviço Web** do seu app desktop ou do seu `yoyocode-server`: URL, token, pronto. Passos de pareamento em [getmcode.lingyun.net](https://getmcode.lingyun.net).

Compose, binários pré-compilados, builds a partir do código e atualizações no lugar estão em [Implantação](https://ijry.github.io/yoyocode-docs/getting-started/deployment); variáveis de ambiente, em [Configuração](https://ijry.github.io/yoyocode-docs/getting-started/configuration).

## 🤝 Como contribuir

Issues e pull requests são bem-vindos. Para compilar o YoYoCode você mesmo, comece por [Desenvolvimento](https://ijry.github.io/yoyocode-docs/reference/development) e [Arquitetura](https://ijry.github.io/yoyocode-docs/reference/architecture).

<a href="https://github.com/ijry/YoYoCode/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=ijry/YoYoCode" alt="Contribuidores do YoYoCode" />
</a>

## ⭐ Histórico de estrelas

<a href="https://www.star-history.com/?repos=ijry%2FYoYoCode&type=date&releases=&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&legend=bottom-right" />
   <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&legend=bottom-right" />
 </picture>
</a>

## 🙏 Agradecimentos

- [Agent Client Protocol](https://agentclientprotocol.com) — a base que permite ao YoYoCode se conectar a todos os agentes que ele suporta
- [Superpowers](https://github.com/obra/superpowers) — alimenta o módulo de habilidades de especialistas do YoYoCode
- [OfficeCLI](https://github.com/iOfficeAI/OfficeCLI) — alimenta o fluxo de trabalho de documentos Office do YoYoCode
- [scientific-agent-skills](https://github.com/K-Dense-AI/scientific-agent-skills) — alimenta as habilidades de Pesquisa científica do YoYoCode (subconjunto licenciado sob MIT)
- [json-render](https://github.com/vercel-labs/json-render) — alimenta os cartões, tabelas e gráficos da Renderização de UI do YoYoCode
- [cua-driver](https://github.com/trycua/cua) — alimenta o Uso do computador do YoYoCode

## 📜 Licença

Apache-2.0. Veja [LICENSE](../../LICENSE).
