# FigCraft bundled extension with design skills

- **Status:** Implemented in the current branch
- **Date:** 2027-01-02
- **Parent:** `docs/superpowers/specs/2026-12-31-figcraft-yoyocode-extension-design.md`

## Goal

Ship one self-contained `yoyocode.figcraft` extension package that contains the live FigCraft canvas, native Agent tools, workspace file bridge, design-router rules, domain design guidelines, and prompt/session injection hooks. A published YoYoCode install should bundle and enable this extension without requiring a separate FigCraft, MCP, or Skill installation.

## Architecture

The extension remains on Codeg's existing extension contract. `contributes.tools` is the primary Agent-facing interface because it preserves conversation routing to the live frame. The package also contains `skills/*.md`; the runtime reads those packaged resources and injects a compact core design instruction at `session.open.before`, then routes a single domain guideline at `prompt.before` with hidden context. No unsupported `contributes.skills` manifest field is introduced.

Release builds produce the extension package before Tauri bundling, map it into the application resources, and perform an idempotent trusted install/update before the extension host startup sequence activates installed extensions.

## Contents of one extension

```text
yoyocode.figcraft/
  codeg-extension.json
  dist/index.js
  ui/figcraft/                 # copied FigCraft HTML/JS/WASM
  skills/
    design-router.md
    design-core.md
    ui-design.md
    mobile-design.md
    landing-page.md
    dashboard-design.md
    poster-design.md
    design-to-code.md
```

## Hook policy

- `session.open.before`: inject the compact design router so ordinary coding sessions are not flooded with design rules.
- `prompt.before`: classify the current prompt and append the core workflow plus one domain guideline (hidden context).
- Non-design prompts receive no domain guideline.
- The router chooses exactly one domain: UI/web app, mobile, landing page, dashboard/table, poster/visual, or design-to-code.
- Rules require structure → content → style → verify, token/spacing/type hierarchy, component states, screenshot/inspection validation, and workspace save.

## MCP policy

The native extension tools remain the source of truth for YoYoCode agents. An MCP contribution is not required for the built-in path and must not create a second FigCraft session. If an external-agent MCP adapter is added later, it must forward to the same live-frame bridge and share the same skill injection policy.

## Release behavior

- The release workflow prepares the FigCraft source checkout at the sibling relative path expected by the package build, builds the extension, and verifies it before Tauri packaging.
- Tauri resources include the built package at `extensions/yoyocode.figcraft`.
- Desktop/server startup performs an idempotent trusted bundled install/update when the resource exists; existing user-installed copies are not overwritten unless the bundled version is newer.
- The extension is enabled by default when the extension switch is enabled; the user can disable it through the existing extension controls.

## Non-goals

- Do not add a core `contributes.skills` field.
- Do not copy WorkBuddy tokens, Ardot URLs, or remote MCP credentials.
- Do not add a second headless FigCraft process for the built-in agent path.
- Do not overwrite a user-installed extension with an older bundled version.
