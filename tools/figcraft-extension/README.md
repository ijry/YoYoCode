# FigCraft for YoYoCode

This package embeds the live `otools-figcraft` WebAssembly canvas in YoYoCode.

## Development

Set `FIGCRAFT_ROOT` to the local `otools-figcraft` checkout. PowerShell:

```powershell
$env:FIGCRAFT_ROOT = 'D:\Repos\xyito\otools\otools-figcraft'
pnpm install
node scripts/sync-tools.mjs --figcraft-root $env:FIGCRAFT_ROOT --write
pnpm run test
pnpm run build:figcraft   # only when FIGCRAFT_ROOT/dist is absent or stale
pnpm run build
pnpm run validate
codeg-cli extension dev dist
```

POSIX shells:

```sh
export FIGCRAFT_ROOT=/path/to/otools-figcraft
pnpm install
node scripts/sync-tools.mjs --figcraft-root "$FIGCRAFT_ROOT" --write
pnpm run test
pnpm run build:figcraft
pnpm run build
pnpm run validate
codeg-cli extension dev dist
```

The MVP lets agents inspect and edit the live canvas, select layers, take screenshots, and export inline content. File-backed `open_file`/`save_file` and path-based export are intentionally refused until a separate file-bridge capability is designed.
