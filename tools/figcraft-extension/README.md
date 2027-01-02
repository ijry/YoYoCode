# FigCraft for YoYoCode

This package embeds the live FigCraft WebAssembly canvas in YoYoCode. The
published extension contains the copied JS/WASM assets and does not require
OTools at runtime.

## Development

When the checkout uses the standard sibling layout, the scripts discover
`otools-figcraft` automatically at the repository-relative path
`../../../../otools/otools-figcraft` (from this package directory). To use a
different checkout, set `FIGCRAFT_ROOT` as an override.

PowerShell:

```powershell
$env:FIGCRAFT_ROOT = '<optional path-to-otools-figcraft>'
pnpm install
pnpm run sync-tools -- --write
pnpm run test
pnpm run build:figcraft   # only when the source dist is absent or stale
pnpm run build
pnpm run validate
codeg-cli extension dev dist
```

POSIX shells:

```sh
export FIGCRAFT_ROOT=/optional/path/to/otools-figcraft
pnpm install
pnpm run sync-tools -- --write
pnpm run test
pnpm run build:figcraft
pnpm run build
pnpm run validate
codeg-cli extension dev dist
```

The extension resolves the active agent conversation's workspace folder and
stores editable `.figcraft` files by default under
`.yoyocode/figcraft/`. PNG/SVG/PDF exports with a path are confined to the same
workspace. The installed package contains the copied FigCraft assets; the
upstream checkout is only a build/update source.

The same package also includes the FigCraft design guidance under `skills/`.
The runtime uses Codeg's existing `session.open.before` and `prompt.before`
hooks to inject the core workflow and route UI, mobile, landing-page,
dashboard, poster, or design-to-code prompts to one domain guideline. No
separate Skill installation is required.
