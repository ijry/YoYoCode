# FigCraft live-canvas extension for YoYoCode

- **Status:** Proposed — awaiting user approval
- **Date:** 2026-12-31
- **Selected approach:** A — extension MVP (static extension tools + live frame bridge)
- **Target:** YoYoCode desktop first, with the same frame package usable in server/browser mode where the extension host is enabled

## Intent

Make the local FigCraft implementation in `D:\Repos\xyito\otools\otools-figcraft` available inside YoYoCode as a real editable canvas. An Agent should be able to open the FigCraft panel, inspect the live document, create and modify nodes, select objects, inspect the live UI, take screenshots, and use the existing FigCraft command/tool semantics without operating a separate headless copy. File-backed export/open/save tools remain visible but fail closed until the file bridge is designed.

The MVP deliberately uses YoYoCode's existing extension surfaces instead of changing the core extension/MCP protocol. It is an extension package with a frame panel, a resident Node runtime, and statically declared model tools. The runtime and frame share a small request/response bridge so Agent calls reach the current live WASM `FigApp`.

## Why this design

The local WorkBuddy Ardot investigation found a remote Streamable HTTP MCP plus an embedded online canvas. FigCraft is different: its MCP layer is WASM in the same WebView and calls the live `FigApp`. YoYoCode currently supports frame panels and extension model tools, but its `contributes.mcp` is process/stdio oriented and has no first-class `webview` backend. The MVP therefore keeps the live canvas in a frame and uses `contributes.tools` as the Agent-facing seam.

This avoids a premature core change while preserving a later migration path to a reusable first-class frame-MCP backend.

## Goals

1. Add a standalone extension package under `tools/figcraft-extension/` with a valid `codeg-extension.json`.
2. Build/copy the FigCraft WebAssembly UI from a configurable `FIGCRAFT_ROOT` (the current development checkout is `D:\Repos\xyito\otools\otools-figcraft`) into the extension's `ui/` package.
3. Open FigCraft as a YoYoCode frame panel in the workspace sidebar and as a full page.
4. Adapt FigCraft's `window.figcraftOtools` host shim to YoYoCode's frame bridge for theme, language, and bridge readiness without reaching for Tauri internals from the sandboxed frame.
5. Expose the current FigCraft MCP tool allowlist as static `contributes.tools` entries, with the input schemas and descriptions pinned/generated from the FigCraft source and filtered by the source `plugin.json` `mcp.expose` list.
6. Route each Agent `tool/call` to the live FigCraft frame and return the exact FigCraft MCP-shaped result to the Agent.
7. Bind a tool call to the frame for the same conversation when possible; otherwise use the most recently live FigCraft frame and refuse clearly when no frame is open.
8. Handle cancellation, frame close/revocation, stale activation, tool timeout, WASM-not-ready, and FigCraft borrow/re-entrancy errors without leaving pending requests behind.
9. Validate the packaged extension with `codeg-cli extension validate` and add automated protocol/bridge tests.
10. Keep all current YoYoCode customizations and the existing extension framework unchanged outside the new extension package.

## Non-goals for the MVP

1. Do not add a new core-level `mcp.backend = "webview"` manifest feature. That is a follow-up design once the MVP proves the bridge contract.
2. Do not connect to Tencent Ardot or any remote design service. FigCraft is local and offline-capable for the canvas operations covered here.
3. Do not provide a native file picker from the frame. YoYoCode's current extension frame API has no general file dialog/read/write surface, and the FigCraft OTools Tauri bridge cannot be reused inside the sandbox.
4. Do not promise full `.figcraft`, `.fig`, SVG, PNG, or PDF open/save round trips in the first slice. The MVP focuses on live document editing, inspection, selection, and screenshot. File-backed export/open/save is a separate follow-up with an explicit capability/security design.
5. Do not support multiple simultaneously active FigCraft canvases for one extension instance. The bridge has one active target per conversation and a deterministic fallback to the most recently connected frame.
6. Do not automatically inject FigCraft resources/prompts into every Agent as native MCP resources/prompts. The configured FigCraft tool allowlist is the MVP contract; resource/prompt parity can be added after the frame bridge is stable. The current OTools manifest exposes a smaller allowlist than the upstream `figcraft_mcp::TOOL_NAMES`; the extension must filter against the checked-in FigCraft manifest rather than hard-code a count.
7. Do not alter the desktop executable name, release workflow, unrelated extensions, or existing generated output.

## Approaches considered

### A — extension MVP (selected)

A frame panel hosts the live FigCraft WASM app. A resident extension runtime handles `tool/call` and `panel/request`. The frame maintains a short-lived long-poll request to the runtime, which lets the runtime deliver an Agent call to the frame even though the current frame protocol is frame-to-process request based.

**Trade-off:** Smallest core change and preserves live-canvas semantics; requires a carefully tested asynchronous bridge and initially has no native file picker/resources.

### B — core WebView MCP backend

Extend YoYoCode manifests, frame registry, MCP launch/broker, and Agent tool discovery so a panel can register dynamic tools/resources/prompts and become an MCP backend.

**Trade-off:** Best long-term reusable architecture, but it changes several security- and lifecycle-sensitive core paths before the FigCraft use case is proven.

### C — independent MCP sidecar

Run an independent FigCraft MCP process and optionally show a separate canvas panel.

**Trade-off:** Standard MCP integration is simple, but it breaks the most important FigCraft property: Agent calls operate on the exact live canvas the user is viewing.

## Proposed architecture

```text
YoYoCode Agent
  -> existing extension-tools companion
  -> ext_yoyocode_figcraft__<tool>
  -> YoYoCode extension runtime (Node)
  -> pending-call queue, matched by conversation/frame
  -> frame `codeg.request("figcraft.bridge.poll", ...)`
  -> frame calls `window.__otoolsMcp.call(name, args)`
  -> FigCraft WASM `figcraftMcpCall`
  -> live FigApp
  -> frame posts `figcraft.bridge.result`
  -> runtime returns the FigCraft result to the Agent
```

### Package layout

The new package is kept outside the main pnpm workspace so its build remains an independently installable extension package:

```text
tools/figcraft-extension/
├── package.json
├── codeg-extension.json
├── README.md
├── src/
│   ├── index.ts                 # extension runtime protocol and bridge
│   ├── bridge.ts                # pending calls, matching and cancellation
│   ├── file-policy.ts           # MVP refusal boundary for unsupported file I/O
│   └── generated-tools.ts       # generated/static FigCraft tool metadata
├── ui/
│   └── figcraft/                # copied/adapted FigCraft dist, not hand-edited
├── scripts/
│   ├── build.mjs                # build runtime + copy FigCraft UI
│   ├── sync-tools.mjs           # regenerate/verify static tool definitions
│   └── verify-package.mjs       # package smoke checks
└── test/
    ├── bridge.test.ts
    ├── runtime.test.ts
    ├── manifest.test.ts
    └── figcraft-shim.test.ts
```

`FIGCRAFT_ROOT` is required by the build script or can be supplied by the developer's local configuration. No machine-specific `D:\` path is committed into the package. The build must fail with an actionable message when the selected FigCraft checkout has no expected `plugin.json`/`dist`/`shell` inputs.

### Extension manifest

The manifest will:

- use a stable id such as `yoyocode.figcraft`;
- require Node `>=20` for the runtime;
- contribute one frame panel, `figcraft`, with `workspace` and `page` placements and a sidebar navigation entry;
- contribute one tool per FigCraft tool id, using the FigCraft input schema and a localized description;
- declare only the capabilities actually needed by the MVP (none if no host API is used beyond frame requests; `folders:read` is not added until file access is designed);
- avoid a `contributes.mcp` entry in this phase because that entry starts an independent stdio server and cannot target the live frame.

Tool ids are the upstream names (`list_commands`, `run_command`, `batch`, etc.) within the extension. YoYoCode's normal `ext_<extension>__<tool>` namespace prevents collisions.

### Static tool metadata

The source of truth remains FigCraft's `figcraft_mcp::tool_definitions()`, filtered by the OTools `plugin.json` `mcp.expose` allowlist. The extension package stores a generated JSON/TypeScript snapshot containing:

- tool name;
- model-facing description;
- object input schema;
- optional object output schema where available;
- a source revision/hash for the FigCraft checkout.

`sync-tools.mjs` must be deterministic. A package verification test must fail if the manifest tool entries and the generated snapshot disagree. This prevents silently exposing an outdated schema after a FigCraft upgrade.

### Frame bridge

The adapted FigCraft `ui/figcraft/index.html` keeps its existing WASM MCP shim and live-app calls, but replaces OTools-only host functions with a YoYoCode adapter:

- `theme()` and `language()` use the Codeg frame context;
- `openFiles()` and `pickSavePath()` return a clear unsupported-MVP error rather than attempting `window.parent.__TAURI_INTERNALS__`;
- `writeHostFile()` returns the same explicit unsupported error;
- `window.__otoolsMcp` remains local to the frame and still calls the WASM exports;
- `codeg.connect()` is initialized before the FigCraft WASM app is expected to receive Agent calls.

The frame starts a poll loop:

1. `codeg.request("figcraft.bridge.poll", { conversationId, frameNonce })`.
2. The runtime holds the request until a matching Agent tool call is queued or the 25-second poll budget expires.
3. On a call, the runtime returns `{ requestId, tool, input }`.
4. The frame invokes `window.__otoolsMcp.call(tool, input)` and sends the result with `figcraft.bridge.result`.
5. The runtime resolves the original `tool/call`, then the frame immediately polls again.
6. On timeout, cancellation, frame revocation, or runtime shutdown, the frame aborts the local call and starts a fresh poll if it is still live.

`requestId` is generated by the runtime, never trusted from the frame, and is single-use. The bridge accepts at most one in-flight FigCraft call per frame because `shell/src/mcp.rs` mutably borrows the live `FigApp`; a second call is queued or refused with a retryable busy error rather than causing re-entrancy.

### Frame selection and conversation binding

Each frame poll registers:

- extension instance/activation (bound by YoYoCode, not supplied by the frame);
- frame nonce;
- `conversationId` from the frame context, when present;
- last-seen timestamp.

For an Agent call:

1. match the call's `conversation_id` to a live frame with the same conversation;
2. otherwise choose the newest live frame in the same extension instance;
3. if no frame is live, return an actionable error: open the FigCraft panel and retry.

The runtime never trusts a frame-provided activation or extension identity. YoYoCode's frame registry remains the authority for frame identity and revocation.

### Result and error mapping

The frame returns the object produced by the existing `window.__otoolsMcp.call` contract. The runtime returns it as the extension tool result, preserving text, structured JSON, and image content where the host supports it. The runtime rejects a serialized result above YoYoCode's 4 MiB extension-protocol limit with `figcraft_result_too_large`; it never retries or truncates a result silently.

Errors are classified for the Agent:

- `figcraft_not_ready`: WASM or the first egui frame has not initialized;
- `figcraft_no_frame`: no live panel is open;
- `figcraft_busy`: another live call is executing;
- `figcraft_cancelled`: the Agent cancelled or the frame was revoked;
- `figcraft_unsupported_file_io`: the requested `open_file`/`save_file`, or an `export`/`screenshot` request that asks for a filesystem path, is outside MVP;
- `figcraft_error`: FigCraft's own tool error.

No error should cause the runtime to retry a destructive tool automatically.

## Security and lifecycle

1. The frame remains sandboxed by YoYoCode's existing frame CSP/resource capability. No arbitrary network origin is added.
2. Only assets under the extension's `ui/` directory are served by the frame resource capability.
3. The runtime trusts only its own pending-call table; a frame cannot select another conversation or activation by writing fields in a result.
4. The extension never imports the WorkBuddy Ardot token, remote connector credentials, or Ardot URLs.
5. Deactivating, updating, or closing the extension cancels all pending frame polls and Agent calls.
6. A frame close/revocation rejects pending calls promptly; the Agent receives an actionable error instead of a hung tool.
7. The extension preserves FigCraft's read-only/destructive descriptions in the generated tool metadata. Current YoYoCode `contributes.tools` has no separate annotation field, so the manifest description is the source of model-facing warnings; the extension does not silently transform `undo`, `redo`, `open_file`, or `save_file` into automatic actions.
8. The package build verifies no absolute local path is embedded in HTML, JS, source maps, or manifest output.

## File I/O follow-up boundary

The MVP's frame adapter must fail closed for file dialogs and host disk writes. A later phase can add a narrow extension API or a runtime file service, but it must first answer:

- which workspace/folder may be accessed;
- whether user approval is required for paths outside the current workspace;
- how binary data is bounded and streamed;
- how export results are attached to the conversation or written to disk;
- how server mode differs from desktop mode.

That follow-up must not be implemented by re-enabling `window.__TAURI_INTERNALS__` from the sandbox.

## Testing and verification

### Automated tests

1. **Bridge queue tests** (`bridge.test.ts`)
   - matches a call to the same `conversationId` first;
   - falls back to the newest live frame;
   - refuses when no frame exists;
   - resolves exactly once on a result;
   - rejects on timeout, cancellation, frame close, and activation revocation;
   - never lets a stale request resolve a newer call.
2. **Runtime protocol tests** (`runtime.test.ts`)
   - `initialize` declares all tool and panel handlers;
   - `panel/request` poll and `tool/call` complete the two-hop round trip;
   - concurrent calls are serialized per frame;
   - a second frame does not receive another conversation's call;
   - malformed frame results and oversized payloads become typed errors.
3. **Manifest tests** (`manifest.test.ts`)
   - `codeg-cli extension validate` accepts the package;
   - all generated tool ids are unique and have object input schemas;
   - the frame entry is under `ui/` and references only packaged resources;
   - no absolute path is present in the package.
4. **FigCraft shim tests** (`figcraft-shim.test.ts`)
   - `window.__otoolsMcp.listTools` and `call` preserve the existing contract;
   - the WASM export is polled without hanging forever;
   - unsupported file operations return the explicit MVP error;
   - a live tool result is forwarded unchanged;
   - screenshot/image results stay within the 4 MiB process message limit;
   - `open_file` and `save_file` fail closed; `export` without a `path` returns inline content, while `export` with a `path` fails with `figcraft_unsupported_file_io`.
5. **Package smoke test**
   - build the local FigCraft UI;
   - build the extension;
   - run `codeg-cli extension validate <package>`;
   - inspect the package tree and verify the expected `ui/figcraft` assets exist.

### Manual acceptance test

On a Windows desktop build with Extensions enabled:

1. install/link the extension with `codeg-cli extension dev`;
2. open the FigCraft sidebar/page panel;
3. ask the current Agent to call `inspect_document`;
4. ask it to create a frame and text/button nodes using `create_node`/`batch`;
5. confirm the visible canvas changes in the same panel;
6. call `screenshot` and confirm the result contains the visible canvas image;
7. confirm that inline `export` returns an image/text result, `export` with a `path` returns the explicit MVP file-I/O error, and `open_file`/`save_file` return the same error without touching disk;
8. close the panel during a long-running call and verify the Agent receives `figcraft_no_frame` or `figcraft_cancelled`, not a hang;
9. reload/disable the extension and confirm old calls cannot reach a new activation.

## Rollout and later migration

Phase 1 ships the extension as a development/installable package. It does not change the YoYoCode core or release artifacts.

After the MVP passes the manual acceptance test, a separate proposal may introduce a generic frame-MCP backend. That later proposal can reuse the tested `requestId`, conversation matching, lifecycle, cancellation, and frame-revocation rules from this extension instead of inventing a second protocol.

## Open decisions for implementation

These are implementation details the builder may settle without changing the selected approach:

- whether the package uses TypeScript or plain ESM for the runtime (TypeScript is preferred because the repository's extension templates already use it);
- whether the generated FigCraft tool snapshot is JSON or a TypeScript module (JSON is preferred for manifest generation and review);
- whether the panel is built as a single `ui/figcraft/index.html` entry or a thin entry plus copied asset directory (the latter is preferred for WASM size and source-map control);
- the builder should allow `export` without a `path` because FigCraft returns inline image/text content, but reject `export` with `path` at the runtime boundary;
- exact user-facing Chinese/English wording for the no-frame and unsupported-file-I/O errors.

The following decisions require user approval only if they are changed: the extension-only route, live-canvas requirement, static tool exposure, no core WebView-MCP change in the MVP, and the explicit file-I/O non-goal.






