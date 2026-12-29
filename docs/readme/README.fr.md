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
  <sub><a href="./README.en.md">English</a> · <a href="../../README.md">简体中文</a> · <a href="./README.zh-TW.md">繁體中文</a> · <a href="./README.ja.md">日本語</a> · <a href="./README.ko.md">한국어</a> · <a href="./README.es.md">Español</a> · <a href="./README.de.md">Deutsch</a> · <strong>Français</strong> · <a href="./README.pt.md">Português</a> · <a href="./README.ar.md">العربية</a></sub>
</p>

<p align="center">
  <strong>L'espace de travail de programmation multi-agents.</strong><br/>
  Faites tourner tous vos agents de codage IA au même endroit — et laissez-les travailler ensemble.
</p>

<h3 align="center"><a href="https://github.com/ijry/YoYoCode/releases/latest"><ins>Télécharger YoYoCode</ins></a> · <a href="https://ijry.github.io/yoyocode-docs"><ins>Documentation</ins></a> · <a href="https://getmcode.lingyun.net"><ins>App · getmcode.lingyun.net</ins></a></h3>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/workspace-dark.png" />
    <img src="../images/workspace-light.png" alt="L'espace de travail YoYoCode : une conversation avec un agent, à côté de ses diffs en direct et des fichiers du projet" width="960" />
  </picture>
</p>

<table>
  <tr>
    <td width="50%" valign="top">🧩 <strong>Une interface pour tous les agents</strong><br/>Vingt agents intégrés, et tout agent ACP peut s'y ajouter — tous affichés sous la même forme de conversation structurée, pas dans un terminal.</td>
    <td width="50%" valign="top">🔎 <strong>Des sessions qui voyagent</strong><br/>Importez, fouillez et reprenez l'historique que chaque agent conserve sur le disque, puis confiez-le à un autre agent.</td>
  </tr>
  <tr>
    <td width="50%" valign="top">🤝 <strong>Des agents qui travaillent ensemble</strong><br/>Déléguez d'un agent à l'autre avec un <code>@</code>, ou mettez en file des tâches à faire qui s'exécutent sans surveillance dans leurs propres worktrees.</td>
    <td width="50%" valign="top">🌍 <strong>Où que vous travailliez</strong><br/>Application de bureau, serveur auto-hébergé ou Docker, iPhone, iPad et Android — et Telegram, Lark ou WeChat.</td>
  </tr>
</table>

## 🆚 Par rapport à Codeg (amont)

[YoYoCode](https://github.com/ijry/YoYoCode) est un fork de [spacering-net/codeg](https://github.com/spacering-net/codeg). Tout ce que fait l'original est ici, et en plus :

| Fonctionnalité | Apport |
|---|---|
| **📬 Une file de messages persistante gérée par le backend** | Le backend Rust gère entièrement la réclamation et la remise des messages en file : réclamation atomique avec confirmation de remise, protection contre la résurrection d'anciennes sauvegardes, et déclencheurs au démarrage / scan toutes les 30 s / changement d'état d'un tour. Sans fenêtre ni connexion ouverte, il ouvre et reconnecte une session lui-même pour que le travail en file continue sans surveillance. |
| **⏸️ Mise en attente à l'arrêt, reprise après erreur** | Arrêter un tour manuellement met en attente les messages filetés au lieu de les laisser déborder sur le suivant ; un tour en échec se met en pause sur un point de reprise persisté et reprend dans le même contexte, les messages suivants n'étant libérés qu'après un vrai succès. |
| **⏰ Envoi programmé de messages de session** | Définissez une heure et le message s'envoie tout seul, avec des préréglages de 30 min / 2 h. Idéal pour un envoi sans surveillance juste après une réinitialisation de quota — un message programmé attend son heure sans bloquer le reste de la file. |
| **🌐 Accès public avec Tailscale Funnel** | Publiez votre service Web en un clic sur une adresse HTTPS publique — connexion et autorisation, approbation des appareils et distinction des problèmes DNS, et nettoyage de ses propres mappages. Les codes QR de jumelage **MCode v2** suivent l'adresse actuelle et portent le jeton d'accès. |
| **📷 Un outil de capture d'écran complet** | Figer l'écran, choisir parmi les fenêtres visibles en ordre d'empilement avec aperçu au survol, ou tracer une zone libre. Ensuite déplacer, redimensionner, annoter, épingler, enregistrer ou copier. Sur macOS, un helper authentifié de courte durée capture nativement via ScreenCaptureKit. |
| **🧠 Changement de modèle et fournisseurs ZCode** | Les changements de modèle dans une session sont persistés et affichés dans l'historique ; les paramètres ZCode ajoutent une liste de fournisseurs qui fixe `ZCODE_PROVIDER` à un compte précis. |
| **📚 Atelier de bande dessinée** | Flux de création amélioré pour l'atelier de bande dessinée. |

Pour la liste complète des changements du fork et leur suivi de l'amont, voir [PLUS-PATCHES.md](../../docs/PLUS-PATCHES.md).

## ✨ Fonctionnalités

<table>
<tr>
<td width="50%" valign="middle">

### Assistants personnels

Des assistants avec leur propre persona et leur mémoire. Discutez avec eux ou mentionnez-les avec `@` dans n'importe quelle conversation ; ils distribuent le travail et le suivent jusqu'à la PR.

[Documentation →](https://docs.codeg.app/guide/assistants) · [Préférences →](https://docs.codeg.app/guide/assistant-preferences)

</td>
<td width="50%" valign="middle">

- **Distribuent le travail** et vérifient les résultats
- **Surveillent les pull requests** et transmettent les retours de revue
- **Répondent à votre place** aux questions des agents
- **Vous tiennent informé** avec un point du matin

</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Une interface pour tous les agents

20 agents intégrés et tout agent ACP, dans un même chat avec cartes d'outils, diffs et réponses interactives.

[Documentation →](https://ijry.github.io/yoyocode-docs/guide/supported-agents) · [Agents personnalisés →](https://ijry.github.io/yoyocode-docs/guide/custom-agents) · [Rendu d'interface →](https://ijry.github.io/yoyocode-docs/guide/skills#cards-tables-and-charts-in-replies)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/agents-dark.gif" />
  <img src="../images/features/agents-light.gif" alt="Une interface pour tous les agents" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Chaque session, à portée de recherche

Importez, recherchez et reprenez vos sessions. Partagez-les avec `@` et classez-les par étiquettes.

[Documentation →](https://ijry.github.io/yoyocode-docs/guide/aggregation) · [Étiquettes →](https://ijry.github.io/yoyocode-docs/guide/workspace#tag-conversations)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/sessions-dark.gif" />
  <img src="../images/features/sessions-light.gif" alt="Chaque session, à portée de recherche" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Collaboration multi-agents

Déléguez avec `@`. Les agents travaillent en parallèle et leurs progrès s'affichent dans votre conversation.

[Documentation →](https://ijry.github.io/yoyocode-docs/guide/multi-agent)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/multi-agent-dark.gif" />
  <img src="../images/features/multi-agent-light.gif" alt="Collaboration multi-agents" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Des tâches à faire exécutées sans surveillance

Planifiez des tâches dans des worktrees dédiés. Les agents travaillent, vous validez les modifications.

[Documentation →](https://ijry.github.io/yoyocode-docs/guide/tasks) · [Traitement automatique →](https://ijry.github.io/yoyocode-docs/guide/repository#let-it-pick-items-up-by-itself)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/todos-dark.gif" />
  <img src="../images/features/todos-light.gif" alt="Des tâches à faire exécutées sans surveillance" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Canevas infini

Disposez chats, fichiers, terminaux et notes sur un canevas infini. Gardez tous vos agents en vue.

[Documentation →](https://ijry.github.io/yoyocode-docs/guide/canvas)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/canvas-dark.gif" />
  <img src="../images/features/canvas-light.gif" alt="Canevas infini" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Bureau, serveur, mobile et chat

Bureau, serveur, Docker ou mobile : retrouvez aussi vos agents sur Telegram, Lark et WeChat.

[Documentation →](https://ijry.github.io/yoyocode-docs/getting-started/deployment) · [Espaces de travail distants →](https://ijry.github.io/yoyocode-docs/guide/workspace#desktop-and-browser) · [getmcode.lingyun.net →](https://getmcode.lingyun.net) · [Canaux de chat →](https://ijry.github.io/yoyocode-docs/guide/chat-channels)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/anywhere-dark.gif" />
  <img src="../images/features/anywhere-light.gif" alt="Bureau, serveur, mobile et chat" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Documents Office et recherche

Créez des fichiers Office avec aperçu en direct et ouvrez des PDF. Des skills de recherche pour chaque agent.

[Documentation →](https://ijry.github.io/yoyocode-docs/guide/office) · [Recherche →](https://ijry.github.io/yoyocode-docs/guide/research)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/office-dark.gif" />
  <img src="../images/features/office-light.gif" alt="Documents Office et recherche" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Utilisation du navigateur et de l'ordinateur

Partagez pages et erreurs du navigateur de bureau. Computer Use (aperçu) pilote les fenêtres partagées.

[Documentation →](https://ijry.github.io/yoyocode-docs/guide/browser) · [Utilisation de l'ordinateur →](https://ijry.github.io/yoyocode-docs/guide/computer-use)

</td>
<td width="50%">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/features/browser-dark.gif" />
  <img src="../images/features/browser-light.gif" alt="Utilisation du navigateur et de l'ordinateur" width="100%" />
</picture>
</td>
</tr>
<tr>
<td width="50%" valign="middle">

### Ligne de commande et CI

`yoyo-cli` relie scripts et CI à un YoYoCode déjà lancé et affiche les réponses ou événements JSON.

[Documentation →](https://ijry.github.io/yoyocode-docs/guide/command-line)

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

Ajoutez à Codeg des panneaux, des commandes, des thèmes et des hooks, ou donnez de nouveaux outils aux agents. À installer depuis le centre d'extensions, npm ou GitHub.

[Documentation →](https://docs.codeg.app/guide/extensions) · [En écrire une →](https://docs.codeg.app/reference/extensions/) · [La faire écrire par un agent →](https://docs.codeg.app/reference/extensions/#let-an-agent-write-it)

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

**Également inclus :**

- **[Toute la boucle d'ingénierie](https://ijry.github.io/yoyocode-docs/guide/workspace)** — éditeur de code, diffs en direct, [Git et worktrees](https://ijry.github.io/yoyocode-docs/guide/git), éditeur de fusion à trois volets, terminaux et vues partagées
- **[Panneau du dépôt](https://ijry.github.io/yoyocode-docs/guide/repository)** — issues, pull requests, vérifications et fusions pour GitHub, GitLab, Gitea et Forgejo ; toute issue ou PR peut devenir une tâche à faire
- **[Automatisations](https://ijry.github.io/yoyocode-docs/guide/automations)** — enregistrez une zone de saisie configurée et exécutez-la sans interface, selon une planification cron ou à la demande
- **[Utilisation des tokens](https://ijry.github.io/yoyocode-docs/guide/token-usage)** — tendances, taux de succès du cache, carte de chaleur d'activité, utilisation par dossier, agent, modèle et session, et ce que cela coûterait aux prix catalogue de l'API
- **[Bifurquer et réorienter](https://ijry.github.io/yoyocode-docs/guide/workspace#follow-along-%E2%80%94-the-conversation)** — sur les agents qui le prennent en charge, faites bifurquer une conversation depuis une réponse terminée, ou envoyez un message dans un tour encore en cours
- **[Compétences](https://ijry.github.io/yoyocode-docs/guide/skills) et [MCP](https://ijry.github.io/yoyocode-docs/guide/mcp)** — packs de compétences par agent, scan MCP local, recherche et installation depuis le registre
- **[Lanceur de projet](https://ijry.github.io/yoyocode-docs/guide/project-boot)** — créez visuellement le squelette d'un nouveau projet, avec un aperçu en direct
- **[Notifications](https://ijry.github.io/yoyocode-docs/reference/settings/general#desktop-notifications)** — notifications du bureau, sons, et un bouton de barre des tâches qui clignote ou une icône du Dock qui rebondit quand un tour se termine ou qu'un agent a besoin de vous
- **[À votre image](https://ijry.github.io/yoyocode-docs/reference/settings/appearance)** — douze thèmes que vous pouvez recolorer token par token, fonds d'écran, rayon des coins, largeur du chat, CSS personnalisé et une mascotte de bureau — dans n'importe laquelle des dix langues de l'interface
- **[Sauvegarde et synchronisation](https://ijry.github.io/yoyocode-docs/reference/settings/system#backup-restore)** — sauvegardes chiffrées et synchronisation de la configuration entre machines, via un fichier ou votre propre serveur WebDAV
- **[Schéma d'URL](../../docs/url-scheme.md)** — `yoyocode://session/<id>` ouvre une conversation depuis une autre application (bureau)
- **Et plus encore** — presque chaque version apporte du nouveau ; les [notes de version](https://github.com/ijry/YoYoCode/releases) en donnent la liste complète

## 🤖 Agents pris en charge

YoYoCode communique avec chaque agent via l'[Agent Client Protocol](https://agentclientprotocol.com) : chacun bénéficie ainsi de la même interface structurée. Vingt sont intégrés, et YoYoCode installe, épingle et met à jour la plupart d'entre eux pour vous :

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
  <a href="https://ijry.github.io/yoyocode-docs/guide/custom-agents"><kbd>+ tout agent ACP</kbd></a>
</p>

Pas dans la liste ? Choisissez n'importe quel agent dans le registre public ACP ou collez son JSON de distribution — YoYoCode l'installe, vérifie qu'il démarre et le traite comme un agent intégré. Prérequis d'exécution et emplacement des sessions de chaque agent : [Agents pris en charge](https://ijry.github.io/yoyocode-docs/guide/supported-agents).

## 📦 Installation

**Bureau** — les installateurs pour macOS, Windows et Linux se trouvent dans les [Releases](https://github.com/ijry/YoYoCode/releases/latest) ; les étapes de mise en place sont dans [Installation](https://ijry.github.io/yoyocode-docs/getting-started/installation).

**Serveur** — faites tourner YoYoCode sans interface et accédez-y depuis n'importe quel navigateur. Sous Linux ou macOS :

```bash
curl -fsSL https://raw.githubusercontent.com/ijry/YoYoCode/main/install.sh | bash
CODEG_STATIC_DIR=/usr/local/share/codeg/web yoyocode-server
```

Sous Windows, dans PowerShell :

```powershell
irm https://raw.githubusercontent.com/ijry/YoYoCode/main/install.ps1 | iex
$env:CODEG_STATIC_DIR="$env:LOCALAPPDATA\yoyocode-server\web"; yoyocode-server
```

**Docker** — le même serveur, dans un conteneur :

```bash
docker run -d -p 18989:18989 -v codeg-data:/data ghcr.io/ijry/YoYoCode:latest
```

Dans les deux cas, ouvrez `http://<host>:18989` dans un navigateur et saisissez le jeton d'accès que le serveur affiche au démarrage (pour le conteneur, `docker logs` le montre), ou définissez `CODEG_TOKEN` pour choisir le vôtre.

**Mobile** — récupérez l'app mobile sur [getmcode.lingyun.net](https://getmcode.lingyun.net) puis pointez-la vers le **service Web** de votre app de bureau ou votre propre `yoyocode-server` : URL, token, c'est tout. Étapes d'appairage dans [getmcode.lingyun.net](https://getmcode.lingyun.net).

Compose, binaires précompilés, compilation depuis les sources et mises à jour sur place sont traités dans [Déploiement](https://ijry.github.io/yoyocode-docs/getting-started/deployment) ; les variables d'environnement dans [Configuration](https://ijry.github.io/yoyocode-docs/getting-started/configuration).

## 🤝 Contribuer

Les issues et les pull requests sont les bienvenues. Pour compiler YoYoCode vous-même, commencez par [Développement](https://ijry.github.io/yoyocode-docs/reference/development) et [Architecture](https://ijry.github.io/yoyocode-docs/reference/architecture).

<a href="https://github.com/ijry/YoYoCode/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=ijry/YoYoCode" alt="Contributeurs de YoYoCode" />
</a>

## ⭐ Historique des étoiles

<a href="https://www.star-history.com/?repos=ijry%2FYoYoCode&type=date&releases=&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&theme=dark&legend=bottom-right" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&legend=bottom-right" />
   <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=ijry/YoYoCode&type=date&legend=bottom-right" />
 </picture>
</a>

## 🙏 Remerciements

- [Agent Client Protocol](https://agentclientprotocol.com) — le socle qui permet à YoYoCode de se connecter à tous les agents qu'il supporte
- [Superpowers](https://github.com/obra/superpowers) — alimente le module de compétences d'experts de YoYoCode
- [OfficeCLI](https://github.com/iOfficeAI/OfficeCLI) — alimente le flux de travail des documents Office de YoYoCode
- [scientific-agent-skills](https://github.com/K-Dense-AI/scientific-agent-skills) — alimente les compétences de Recherche scientifique de YoYoCode (sous-ensemble sous licence MIT)
- [json-render](https://github.com/vercel-labs/json-render) — alimente les cartes, tableaux et graphiques du Rendu d'interface de YoYoCode
- [cua-driver](https://github.com/trycua/cua) — alimente l'Utilisation de l'ordinateur de YoYoCode

## 📜 Licence

Apache-2.0. Voir [LICENSE](../../LICENSE).
