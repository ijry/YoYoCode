# FigCraft Live-Canvas Extension for YoYoCode Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use `superpowers:executing-plans` to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build an installable YoYoCode extension that embeds the live FigCraft WASM canvas and exposes the OTools FigCraft MCP allowlist as Agent-callable extension tools without creating a headless duplicate.

**Architecture:** A resident Node extension process registers all generated `contributes.tools` handlers and two frame requests (`figcraft.bridge.poll` and `figcraft.bridge.result`). The sandboxed FigCraft frame polls the runtime through the existing `codeg.request()` bridge, invokes its local `window.__otoolsMcp` WASM shim, and returns the MCP-shaped result. A bounded bridge matches calls to a conversation when possible, falls back to the newest live frame, serializes one call per frame, and cancels on frame revocation or extension shutdown.

**Tech Stack:** TypeScript, Node.js 20+, `@spacering-net/codeg-extension` `^1.6.0`, esbuild, Vitest, the existing `codeg-cli extension validate` workflow, FigCraft's Rust/WASM build (`trunk` through `otools-figcraft/scripts/build-wasm.mjs`), and the upstream `figcraft_mcp::tool_definitions()` catalogue.

**Spec:** `docs/superpowers/specs/2026-12-31-figcraft-yoyocode-extension-design.md`

## Global Constraints

- Create the extension only under `tools/figcraft-extension/`; do not modify YoYoCode core extension/MCP/frame code in the MVP.
- Use extension id `yoyocode.figcraft`, package version `0.1.0`, manifest `format: 1`, `api: 1`, and `runtime.node: ">=20"`.
- The manifest's frame panel id is `figcraft`, its entry is `ui/figcraft/index.html`, and it has `workspace` and `page` placements with a page navigation row.
- Register process handlers through the SDK APIs `codeg.tools.handle(id, handler)` and `codeg.panels.handle(panel, name, handler)` from `@spacering-net/codeg-extension` `^1.6.0`.
- Keep the FigCraft tool source of truth in `FIGCRAFT_ROOT`; filter `figcraft_mcp::tool_definitions()` through `FIGCRAFT_ROOT/plugin.json` `mcp.expose` rather than hard-coding a count.
- The current OTools allowlist is the 18 names in `plugin.json`: `list_commands`, `run_command`, `batch`, `create_node`, `set_properties`, `inspect_document`, `get_node`, `select`, `export`, `screenshot`, `open_file`, `save_file`, `undo`, `redo`, `pointer`, `key`, `type_text`, `inspect_ui`.
- Poll requests may wait at most 25 seconds, below YoYoCode's 30-second `panel/request` timeout; every poll must honor the SDK `AbortSignal`.
- The extension protocol's message limit is 4 MiB; reject a serialized FigCraft result above `4 * 1024 * 1024 - 4096` bytes rather than truncating or retrying it.
- `open_file` and `save_file` always fail closed in the MVP. `export` and `screenshot` may return inline content, but a request containing a filesystem `path` fails with `figcraft_unsupported_file_io`.
- No WorkBuddy/Ardot URLs, tokens, Connector credentials, or Tauri internals may be copied into the extension.
- No FigCraft resources/prompts are exposed as native YoYoCode resources/prompts in this phase.
- Keep machine-specific paths out of committed package files; `FIGCRAFT_ROOT` is an explicit build input.
- Every task ends with its focused test command and a separate commit; do not stage existing unrelated untracked files.

## Review Focus

- **No live frame:** a tool call must fail promptly with `figcraft_no_frame`, not wait forever; pinned by the runtime test that calls a tool before any poll registration.
- **Conversation routing:** a call must prefer a frame polling the same `conversationId`, then fall back to the newest live frame; pinned by bridge tests with two registered frames.
- **Stale identity/result:** a result for an unknown or already-completed `requestId` must be rejected and must not resolve a later call; pinned by bridge stale-result tests.
- **Cancellation/revocation:** aborting a tool, aborting a poll, unregistering a frame, and deactivating the extension must release every pending promise; pinned by bridge and runtime cancellation tests.
- **Large or unsafe output:** oversized image/JSON results and file-backed `open_file`/`save_file`/`export` calls must fail closed without truncation or disk access; pinned by result-limit and file-policy tests.

## File Structure

```text
tools/figcraft-extension/
├── package.json
├── tsconfig.json
├── codeg-extension.json
├── README.md
├── scripts/
│   ├── sync-tools.mjs
│   ├── adapt-figcraft-ui.mjs
│   ├── build.mjs
│   └── verify-package.mjs
├── src/
│   ├── index.ts
│   ├── bridge.ts
│   ├── errors.ts
│   ├── file-policy.ts
│   └── generated-tools.json
└── test/
    ├── bridge.test.ts
    ├── file-policy.test.ts
    ├── manifest.test.ts
    ├── runtime.test.ts
    ├── figcraft-shim.test.ts
    ├── build.test.ts
    └── fixtures/
        ├── tool-definitions.json
        └── figcraft-dist/
```

The generated FigCraft UI is staged during `npm run build` and is not hand-edited in the extension source. The package build copies the staged result to `dist/ui/figcraft/` and the manifest entry stays `ui/figcraft/index.html`.

---

### Task 1: Scaffold the standalone extension package

**Files:**
- Create: `tools/figcraft-extension/package.json`
- Create: `tools/figcraft-extension/tsconfig.json`
- Create: `tools/figcraft-extension/README.md`
- Create: `tools/figcraft-extension/codeg-extension.json`
- Create: `tools/figcraft-extension/scripts/build.mjs`
- Test: `tools/figcraft-extension/test/manifest.test.ts`\n- Test: `tools/figcraft-extension/test/build.test.ts`

**Interfaces:**
- The manifest declares `runtime.main: "dist/index.js"`, panel `figcraft`, panel entry `ui/figcraft/index.html`, and no `contributes.mcp` entry.
- `package.json` pins `@spacering-net/codeg-extension` to `^1.6.0`, uses Node 20-compatible TypeScript/esbuild/Vitest tooling, and exposes `sync-tools`, `build`, `validate`, `test`, and `dev` scripts.
- `scripts/build.mjs` exports `buildPackage(options)` for tests and accepts `FIGCRAFT_ROOT` through the process environment in normal use. The package-local Vitest config is `vitest.config.ts` so root workspace test globs cannot shadow package tests.

- [ ] **Step 1: Write the failing manifest tests**

  In `test/manifest.test.ts`, assert the fixed manifest shape: `format === 1`, `id === "yoyocode.figcraft"`, `version === "0.1.0"`, `api === 1`, `runtime.node === ">=20"`, `runtime.main === "dist/index.js"`, exactly one `figcraft` frame panel with `workspace`/`page` placements and `nav`, and no `contributes.mcp` server.

  Run: `pnpm exec vitest run test/manifest.test.ts`

  Expected: FAIL because the package does not exist yet.

- [ ] **Step 2: Create the package skeleton and fixed manifest**

  Create the package with no dependency on the root `package.json`. Set package name `@yoyocode/figcraft-extension`, keep it private, and use local `pnpm` scripts. Add the fixed manifest fields above and an empty generated `contributes.tools` array; Task 2 fills the tools deterministically.

  Use strict TypeScript, ES2022, bundler module resolution, Node types, no emit, and include `src` and `test`.

  Implement the initial `build.mjs` shell so it refuses a missing `FIGCRAFT_ROOT`, cleans only this package's `dist/`, copies the manifest and README, and reports explicit missing-runtime/UI errors. Do not run it against the real FigCraft checkout yet.

- [ ] **Step 3: Run the focused tests**

  Run: `pnpm exec vitest run test/manifest.test.ts`

  Expected: PASS.

- [ ] **Step 4: Commit the package scaffold**

  ```bash
  git add tools/figcraft-extension
  git commit -m "feat(figcraft): scaffold YoYoCode extension package"
  ```

---

### Task 2: Generate the FigCraft tool catalogue and manifest contributions

**Files:**
- Create: `tools/figcraft-extension/scripts/sync-tools.mjs`
- Create: `tools/figcraft-extension/src/generated-tools.json`
- Create: `tools/figcraft-extension/test/fixtures/tool-definitions.json`
- Create: `tools/figcraft-extension/test/tool-sync.test.ts`
- Modify: `tools/figcraft-extension/codeg-extension.json`
- Modify: `tools/figcraft-extension/package.json`
- Modify: `tools/figcraft-extension/test/manifest.test.ts`

**Interfaces:**
- CLI: `node scripts/sync-tools.mjs --figcraft-root <absolute-path> --write` generates the snapshot and manifest; `--from-definitions <json> --write` uses a fixture for tests; `--check` exits nonzero when generated files are stale.
- Generated entry shape: `{ name: string, description: string, inputSchema: object, annotations?: { readOnly?: boolean, destructive?: boolean } }`.
- The generated manifest contributes one `{ id, description: { en, "zh-CN" }, input }` object per allowlisted tool; descriptions append `[Read-only]` or `[Destructive]` from OTools annotations because YoYoCode's `ToolContribution` has no annotation field.

- [ ] **Step 1: Write generator tests**

  Make the fixture contain allowlisted tools, one upstream tool not in `mcp.expose`, one missing allowlist name, a read-only annotation, a destructive annotation, and an invalid non-object schema. Tests must assert that the generator:
  - preserves the exact OTools allowlist order;
  - refuses an allowlist name missing from `tool_definitions()`;
  - filters non-allowlisted upstream tools;
  - refuses non-object `inputSchema` values;
  - adds the annotation text deterministically;
  - writes identical output on two runs.

  Run: `pnpm exec vitest run test/tool-sync.test.ts`

  Expected: FAIL because the generator is absent.

- [ ] **Step 2: Implement the upstream dump and deterministic writer**

  Implement `scripts/sync-tools.mjs` as follows:
  1. read `FIGCRAFT_ROOT/plugin.json` and validate `mcp.expose` and `mcp.annotations`;
  2. when `--figcraft-root` is used, read upstream `crates/mcp/src/tools.rs` and `crates/engine/src/automation/inspect.rs`; create a temporary standalone Rust helper with the exact upstream schema helpers, `tool_definitions()` and `tools()` source span plus the upstream `NODE_KEYS` constant; remove only the `#[cfg(not(target_arch = "wasm32"))]` `agent_folders` tool because the OTools WebAssembly package cannot compile/expose it; compile with `serde_json` and parse stdout;
  3. when `--from-definitions` is used, use the fixture JSON instead;
  4. filter and validate the allowlist, normalize descriptions/annotations, and write `src/generated-tools.json` with stable two-space JSON;
  5. update only the generated `contributes.tools` array in `codeg-extension.json`, preserving the fixed manifest fields;
  6. support `--check` by regenerating in memory and comparing bytes without modifying files.

  Do not commit the temporary Rust helper or any generated absolute path. The generated JSON must contain the upstream commit SHA parsed from `FIGCRAFT_ROOT/upstream.pin` so a FigCraft upgrade makes drift visible. This extraction keeps the schema source in the upstream Rust source while avoiding compilation of the full engine/native graph.

- [ ] **Step 3: Run generator and manifest tests**

  Run: `pnpm exec vitest run test/tool-sync.test.ts test/manifest.test.ts`

  Expected: PASS, with exactly 18 manifest tools and unique ids.

- [ ] **Step 4: Commit the generated catalogue**

  ```bash
  git add tools/figcraft-extension
  git commit -m "feat(figcraft): generate Agent tool catalogue from FigCraft"
  ```

---

### Task 3: Implement the bounded live-frame bridge

**Files:**
- Create: `tools/figcraft-extension/src/errors.ts`
- Create: `tools/figcraft-extension/src/bridge.ts`
- Create: `tools/figcraft-extension/test/bridge.test.ts`

**Interfaces:**

`src/errors.ts`:

```ts
export type FigCraftErrorCode =
  | "figcraft_no_frame"
  | "figcraft_busy"
  | "figcraft_cancelled"
  | "figcraft_stale_result"
  | "figcraft_invalid_result"
  | "figcraft_result_too_large"
  | "figcraft_unsupported_file_io"
  | "figcraft_error"

export class FigCraftError extends Error {
  readonly code: FigCraftErrorCode
  constructor(code: FigCraftErrorCode, message: string)
}
```

`src/bridge.ts`:

```ts
export interface FigCraftMcpResult {
  content: readonly Record<string, unknown>[]
  isError?: boolean
  structuredContent?: unknown
  [key: string]: unknown
}

export interface FigCraftPollInput {
  frameNonce: string
  conversationId?: string
}

export interface FigCraftResultInput {
  frameNonce: string
  requestId: string
  result: FigCraftMcpResult
}

export interface FigCraftToolCall {
  requestId: string
  tool: string
  input: unknown
}

export interface FigCraftBridgeOptions {
  now?: () => number
  pollTimeoutMs?: number
  callTimeoutMs?: number
  maxQueuedCallsPerFrame?: number
}

export class FigCraftBridge {
  constructor(options?: FigCraftBridgeOptions)
  poll(input: FigCraftPollInput, signal: AbortSignal): Promise<FigCraftToolCall | null>
  call(tool: string, input: unknown, conversationId: string | undefined, signal: AbortSignal): Promise<FigCraftMcpResult>
  complete(input: FigCraftResultInput): void
  unregister(frameNonce: string): void
  shutdown(reason?: string): void
}
```

The default poll timeout is `25_000`, the default call timeout is `25_000`, and the default per-frame queue cap is `8`.

- [ ] **Step 1: Write failing bridge tests**

  Cover these exact cases:
  - `poll()` registers a frame and returns `null` after 25 seconds when no call arrives;
  - `call()` rejects with `figcraft_no_frame` before any frame polls;
  - a polling frame with the same conversation receives the call before a newer unrelated frame;
  - with no same-conversation frame, the newest live frame receives the call;
  - a second call queues behind the first on the same frame and is returned only after `complete()`;
  - a frame queue at capacity rejects with `figcraft_busy`;
  - `complete()` resolves exactly one matching call;
  - duplicate/unknown request ids reject with `figcraft_stale_result` and cannot resolve a later call;
  - aborting the tool signal rejects with `figcraft_cancelled` and removes the pending request;
  - aborting a poll removes only the poll waiter;
  - `unregister()` rejects in-flight and queued calls and prevents future delivery;
  - `shutdown()` rejects every pending promise;
  - a result whose `JSON.stringify()` length is greater than `4 * 1024 * 1024 - 4096` rejects with `figcraft_result_too_large`.

  Run: `pnpm exec vitest run test/bridge.test.ts`

  Expected: FAIL because the bridge is absent.

- [ ] **Step 2: Implement errors and bridge state**

  Keep all mutable state in `FigCraftBridge`: frame records keyed by `frameNonce`, each with conversation id, last-seen timestamp, current request id, queued calls, and an optional poll waiter. Generate request ids inside the runtime with `crypto.randomUUID()` and never accept a frame-supplied request id for a new call.

  `poll()` must validate a non-empty nonce, refresh the frame's `lastSeen`, return the next queued call when the frame is idle, and otherwise wait until a call arrives, the 25-second timer expires, or the supplied signal aborts. `call()` chooses a frame by same conversation first and newest `lastSeen` second, rejects when none exists, enqueues with the per-frame cap, and waits for `complete()` or cancellation/timeout.

  `complete()` must match both `frameNonce` and `requestId`, validate the result shape, enforce the serialized-size limit, resolve the original call, clear the frame's in-flight slot, and wake the next poll. It must never accept a result for another frame or a request that has already completed.

- [ ] **Step 3: Run bridge tests**

  Run: `pnpm exec vitest run test/bridge.test.ts`

  Expected: PASS with no open-handle warning.

- [ ] **Step 4: Commit the bridge**

  ```bash
  git add tools/figcraft-extension/src tools/figcraft-extension/test/bridge.test.ts
  git commit -m "feat(figcraft): add bounded live-frame bridge"
  ```

---

### Task 4: Connect the bridge to the YoYoCode extension runtime

**Files:**
- Create: `tools/figcraft-extension/src/file-policy.ts`
- Create: `tools/figcraft-extension/src/index.ts`
- Create: `tools/figcraft-extension/test/file-policy.test.ts`
- Create: `tools/figcraft-extension/test/runtime.test.ts`
- Modify: `tools/figcraft-extension/package.json`

**Interfaces:**

`src/file-policy.ts`:

```ts
export function assertFilePolicy(tool: string, input: unknown): void
```

It throws `FigCraftError("figcraft_unsupported_file_io", ...)` for `open_file`, `save_file`, `export` with a non-empty `path`, or `screenshot` with a non-empty `path`; it does nothing for allowed inline editing/inspection calls.

`src/index.ts` must default-export `defineExtension({ activate, deactivate })` and register:

```ts
codeg.tools.handle(toolId, (input, context) => Promise<unknown>)
codeg.panels.handle(
  "figcraft",
  "figcraft.bridge.poll",
  (input, context) => Promise<FigCraftToolCall | null>
)
codeg.panels.handle(
  "figcraft",
  "figcraft.bridge.result",
  (input, context) => Promise<{ ok: true }>
)
```

`activate()` registers all 18 generated tool ids, constructs one `FigCraftBridge`, and uses `context.conversationId` as the routing key. `deactivate()` calls `bridge.shutdown("extension deactivated")`.

- [ ] **Step 1: Write file-policy tests**

  Assert that `open_file({path: ...})`, `save_file({path: ...})`, `export({path: ...})`, and `screenshot({path: ...})` throw the exact `figcraft_unsupported_file_io` code. Assert that `export({format: "png"})`, `export({format: "svg"})`, `screenshot({})`, `inspect_document({})`, and `batch({commands: []})` pass. Assert that `null`, arrays, and non-string `path` values do not bypass the explicit open/save refusal.

  Run: `pnpm exec vitest run test/file-policy.test.ts`

  Expected: FAIL because the policy is absent.

- [ ] **Step 2: Implement the runtime registration**

  Use `createTestHost` from `@spacering-net/codeg-extension/testing` in tests, not a hand-written JSON-RPC fake. Register each generated tool with `codeg.tools.handle`. A tool handler first applies `assertFilePolicy`, then calls `bridge.call(tool, input, context.conversationId, context.signal)`.

  Panel input validation must require an object with a non-empty `frameNonce`; `conversationId` is optional and normalized to `undefined` when absent. Result validation must require `frameNonce`, `requestId`, and an object with a `content` array. The panel result handler calls `bridge.complete()` and returns `{ ok: true }` only after validation.

  If a bridge/file-policy error is thrown, preserve its code in the error message (`figcraft_no_frame: ...`, etc.) so the Agent receives an actionable failure. A FigCraft MCP result with `isError: true` is returned as data unchanged; it is not retried by the runtime.

- [ ] **Step 3: Write runtime tests before the implementation is considered complete**

  `test/runtime.test.ts` must assert:
  - after `host.load(extension)`, `initializeResult.handlers.tools` equals the 18 generated ids and `handlers.panels` contains `figcraft`;
  - `host.callTool("inspect_document", {}, "conversation-1")` remains pending until `host.requestPanel("figcraft", "figcraft.bridge.poll", { frameNonce: "frame-a", conversationId: "conversation-1" })` returns the call, then `host.requestPanel("figcraft", "figcraft.bridge.result", { frameNonce: "frame-a", requestId, result })` makes the original tool call resolve to the same result;
  - calling a tool before polling returns an error containing `figcraft_no_frame`;
  - a cancelled `host.callTool` releases the bridge call and later polling returns no stale work;
  - `host.unload()` rejects a pending poll/tool pair rather than hanging;
  - unsupported file calls never reach a frame poll;
  - a malformed or oversized frame result is rejected and does not resolve the Agent call.

  Run: `pnpm exec vitest run test/file-policy.test.ts test/runtime.test.ts`

  Expected: FAIL until the runtime is implemented, then PASS.

- [ ] **Step 4: Run the complete extension unit suite**

  Run: `pnpm exec vitest run test/bridge.test.ts test/file-policy.test.ts test/runtime.test.ts test/manifest.test.ts test/tool-sync.test.ts`

  Expected: PASS.

- [ ] **Step 5: Commit runtime integration**

  ```bash
  git add tools/figcraft-extension
  git commit -m "feat(figcraft): expose live canvas tools through extension runtime"
  ```

---

### Task 5: Adapt and package the FigCraft WebView

**Files:**
- Create: `tools/figcraft-extension/scripts/adapt-figcraft-ui.mjs`
- Create: `tools/figcraft-extension/test/figcraft-shim.test.ts`
- Create: `tools/figcraft-extension/test/fixtures/figcraft-dist/index.html`
- Create: `tools/figcraft-extension/test/fixtures/figcraft-dist/app.js`
- Modify: `tools/figcraft-extension/scripts/build.mjs`
- Modify: `tools/figcraft-extension/package.json`
- Modify: `tools/figcraft-extension/README.md`

**Interfaces:**

`scripts/adapt-figcraft-ui.mjs` exports:

```ts
export interface AdaptOptions {
  sourceDir: string
  destinationDir: string
  bridgeScript?: string
}

export function adaptFigCraftUi(options: AdaptOptions): Promise<void>
```

The adapted frame must expose the existing `window.__otoolsMcp.listTools()` and `window.__otoolsMcp.call(name, args)` contract, and must start the following loop after `connect()` resolves:

```ts
frame.request("figcraft.bridge.poll", {
  frameNonce,
  conversationId: frame.context.conversation?.conversationId,
})
```

When a call is returned, it invokes `window.__otoolsMcp.call(call.tool, call.input)` and sends:

```ts
frame.request("figcraft.bridge.result", {
  frameNonce,
  requestId: call.requestId,
  result,
})
```

- [ ] **Step 1: Write the shim tests**

  Use a VM/jsdom-style fake `window` and fake WASM exports to assert:
  - the adapted HTML contains no `window.__TAURI_INTERNALS__`, WorkBuddy Ardot URL, or Connector token;
  - `theme()` and `language()` read the current Codeg frame context;
  - `openFiles()`, `pickSavePath()`, and `writeHostFile()` reject with `figcraft_unsupported_file_io`;
  - `listTools()` waits for `figcraftMcpListTools` and returns its parsed array;
  - `call()` waits for `figcraftMcpCall`, forwards the exact tool name and arguments, and preserves the MCP result;
  - the poll loop sends the frame nonce and conversation id, forwards one returned call, and sends the matching result id;
  - a revoked frame stops polling and does not send a late result.

  Run: `pnpm exec vitest run test/figcraft-shim.test.ts`

  Expected: FAIL because the adapter is absent.

- [ ] **Step 2: Implement the HTML/WASM adapter**

  `adaptFigCraftUi()` copies the built FigCraft `dist/` tree into a staging directory, rewrites only the marked `window.figcraftOtools` host bridge, and injects the frame bridge script. Preserve the existing FigCraft WASM exports and `window.__otoolsMcp` wrappers; do not copy OTools file-dialog code or Tauri IPC fallbacks into the package.

  The frame bridge creates a random `frameNonce` once per iframe, calls `connect()` once, tracks context through `onContext`, and keeps polling while `!frame.revoked`. A `null` poll result starts the next poll. A thrown `request()` or revoked frame stops the loop and aborts the current local FigCraft call. Use `crypto.randomUUID()` with a non-crypto fallback only for test environments.

- [ ] **Step 3: Extend the package builder**

  Complete `scripts/build.mjs` so it:
  1. requires `FIGCRAFT_ROOT` and verifies `plugin.json` plus an existing `dist/` directory;
  2. bundles `src/index.ts` to `dist/dist/index.js` with esbuild, Node 20, CommonJS, and all dependencies bundled;
  3. calls `adaptFigCraftUi()` to stage/copy `FIGCRAFT_ROOT/dist/` under `dist/ui/figcraft/`;
  4. copies `codeg-extension.json`, `README.md`, and the generated tool snapshot metadata needed for package inspection;
  5. writes `dist/package.json` with only the package name, version, and sorted `files` list;
  6. fails if any committed or generated package file contains the absolute `FIGCRAFT_ROOT` path, `__TAURI_INTERNALS__`, or a trusted remote design URL.

  Add `build:figcraft: "node scripts/build.mjs --build-figcraft"` to `package.json`. In that mode, `build.mjs` invokes `process.execPath` on `FIGCRAFT_ROOT/scripts/build-wasm.mjs` with `cwd: FIGCRAFT_ROOT`; keep ordinary `build` from rebuilding Rust/WASM when a valid `FIGCRAFT_ROOT/dist/` already exists.

- [ ] **Step 4: Run shim and builder tests**

  Run: `pnpm exec vitest run test/figcraft-shim.test.ts test/build.test.ts`

  Expected: PASS using the fixture FigCraft dist tree.

- [ ] **Step 5: Commit the FigCraft WebView adapter**

  ```bash
  git add tools/figcraft-extension
  git commit -m "feat(figcraft): package live WASM canvas frame"
  ```

---

### Task 6: Verify the installable package and document the development loop

**Files:**
- Create: `tools/figcraft-extension/scripts/verify-package.mjs`
- Create: `tools/figcraft-extension/test/package.test.ts`
- Modify: `tools/figcraft-extension/README.md`
- Modify: `tools/figcraft-extension/package.json`

**Interfaces:**

`scripts/verify-package.mjs` exports:

```ts
export interface PackageReport {
  toolCount: number
  frameEntry: string
  wasmFiles: string[]
  absolutePathLeaks: string[]
}

export function verifyPackage(distDir: string): PackageReport
```

The command-line mode exits nonzero for missing `dist/dist/index.js`, missing `dist/ui/figcraft/index.html`, a tool count other than 18, missing WASM assets, invalid manifest paths, absolute path leaks, or forbidden OTools/Tauri/Ardot bridge strings. It also invokes `codeg-cli extension validate dist` as the final manifest/package check.

- [ ] **Step 1: Write package verification tests**

  Build a fixture package into a temporary directory and assert:
  - `codeg-extension.json` contains exactly 18 generated tools and the frame entry;
  - `dist/dist/index.js` exists;
  - `dist/ui/figcraft/index.html` and at least one `.wasm` asset exist;
  - all manifest paths resolve inside `dist/`;
  - no absolute `FIGCRAFT_ROOT` path, `__TAURI_INTERNALS__`, `ardot.tencent.com`, or WorkBuddy token/header string appears in package text;
  - mutating a fixture to remove a WASM asset or add an absolute path makes verification fail.

  Run: `pnpm exec vitest run test/package.test.ts`

  Expected: FAIL until verification is implemented.

- [ ] **Step 2: Implement verification and package scripts**

  Implement `verifyPackage(distDir)` with path normalization and a recursive text scan limited to package text/JSON/HTML/JS files. Add scripts:
  - `sync-tools`: `node scripts/sync-tools.mjs` (the caller supplies `--figcraft-root`/`--write` or `--check` after `--`);
  - `build`: `node scripts/build.mjs`;
  - `validate`: `node scripts/verify-package.mjs && codeg-cli extension validate dist`;
  - `test`: `vitest run`;
  - `dev`: `codeg-cli extension dev dist`.

  Update `README.md` with the Windows and POSIX development sequence using the environment variable, not a committed machine path:
  1. set `FIGCRAFT_ROOT` to the local `otools-figcraft` checkout;
  2. install package dependencies;
  3. run `sync-tools`;
  4. run `build:figcraft` when `FIGCRAFT_ROOT/dist` is absent or stale;
  5. run `build`, `validate`, and `codeg-cli extension dev dist`;
  6. explain that inline editing/inspection/screenshot and inline export work in MVP, while file-backed open/save/path export are intentionally refused.

- [ ] **Step 3: Run the full extension checks with the FigCraft checkout**

  From `tools/figcraft-extension` with `FIGCRAFT_ROOT` set to the user's `otools-figcraft` checkout, run:

  ```bash
  pnpm install
  pnpm run sync-tools
  pnpm run test
  pnpm run build:figcraft
  pnpm run build
  pnpm run validate
  ```

  Expected:
  - all Vitest tests pass;
  - `dist/` contains the bundled runtime and the copied FigCraft WASM UI;
  - `codeg-cli extension validate dist` succeeds;
  - no absolute local path or forbidden remote/host bridge string is in the package.

- [ ] **Step 4: Perform the manual acceptance test**

  With YoYoCode desktop running and Extensions enabled:
  1. run `codeg-cli extension dev dist`;
  2. open the FigCraft sidebar/page panel;
  3. ask the current Agent to call `inspect_document`;
  4. ask it to create a frame and text/button nodes using `create_node`/`batch`;
  5. confirm the visible canvas changes in the same panel;
  6. call `screenshot` and confirm the result contains the visible canvas image;
  7. confirm inline `export` returns image/text content, while `export` with `path`, `open_file`, and `save_file` return `figcraft_unsupported_file_io` without touching disk;
  8. close the panel during a long-running call and verify the Agent receives `figcraft_no_frame` or `figcraft_cancelled`, not a hang;
  9. reload/disable the extension and confirm old calls cannot reach a new activation.

- [ ] **Step 5: Commit verification and documentation**

  ```bash
  git add tools/figcraft-extension
  git commit -m "test(figcraft): verify installable extension package"
  ```

## Final Verification Checklist

- [ ] `pnpm exec vitest run` passes in `tools/figcraft-extension`.
- [ ] `node scripts/sync-tools.mjs --figcraft-root "$FIGCRAFT_ROOT" --check` reports no generated drift.
- [ ] `pnpm run validate` passes with the real FigCraft build output.
- [ ] `codeg-cli extension dev dist` loads the panel and the Agent can call at least `inspect_document`, `create_node`, `batch`, `select`, `screenshot`, and inline `export`.
- [ ] `open_file`, `save_file`, and path-based export are explicitly refused.
- [ ] Closing/reloading/disabling the extension releases pending bridge calls.
- [ ] `git status --short` shows only intentional extension changes; existing unrelated untracked files remain untouched.

## Self-Review

- **Spec coverage:** Tasks 1–2 cover the standalone package, manifest, generated static tools, and FigCraft allowlist. Task 3 covers live-frame routing, conversation matching, serialization, cancellation, and revocation. Task 4 covers SDK tool/panel handlers and file-policy failures. Task 5 covers the live FigCraft WASM UI and host shim. Task 6 covers validation, docs, and manual acceptance. No spec goal is left without a task.
- **Step scan:** Each task has failing tests, one implementation boundary, a focused verification command, and a commit. No task asks the implementer to modify YoYoCode core or make an unbounded design choice.
- **Type consistency:** `FigCraftBridge.poll/call/complete`, `FigCraftError`, `assertFilePolicy`, `buildPackage`, `adaptFigCraftUi`, and `verifyPackage` are defined once and consumed consistently by later tasks.
- **Review focus:** All five high-risk input classes are pinned by bridge, runtime, shim, file-policy, or package tests.
- **Proportion:** The plan describes interfaces, exact test assertions, paths, and commands without reproducing implementation bodies.




