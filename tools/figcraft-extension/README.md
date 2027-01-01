# FigCraft for YoYoCode

This package embeds the live `otools-figcraft` WebAssembly canvas in YoYoCode.

## Development

Set `FIGCRAFT_ROOT` to the local `otools-figcraft` checkout, then run:

```sh
pnpm install
node scripts/sync-tools.mjs --figcraft-root "$FIGCRAFT_ROOT" --write
pnpm run build
pnpm run validate
codeg-cli extension dev dist
```

The MVP lets agents inspect and edit the live canvas, select layers, take screenshots, and export inline content. File-backed open/save and path-based export are intentionally refused until a separate file-bridge capability is designed.
