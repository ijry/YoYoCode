# FigCraft bundled extension with design skills Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Package FigCraft, design Skill resources, prompt routing, and release-time installation as one built-in `yoyocode.figcraft` extension.

**Architecture:** Keep Codeg's extension contract unchanged. Extend the existing FigCraft runtime with packaged Skill resources and `session.open.before`/`prompt.before` hooks. Add a trusted bundled-extension installer seam to the host startup and include the built package in Tauri resources and release workflow.

**Tech Stack:** TypeScript, Vitest, Node/esbuild, Rust/Tauri extension host, GitHub Actions.

**Spec:** `docs/superpowers/specs/2027-01-02-figcraft-bundled-design-skills.md`

## Global Constraints

- One package is the deliverable: `yoyocode.figcraft` contains tools, frame, WASM, file bridge, and design Skill resources.
- Do not introduce `contributes.skills`; use existing hook contributions.
- Native `contributes.tools` remains the primary built-in Agent seam.
- Never add Ardot URLs, WorkBuddy credentials, or absolute local paths to the package.
- Bundled install is idempotent and must not downgrade a newer installed extension.
- Do not modify unrelated untracked scratch files.

## Review Focus

- A non-design prompt must receive no design injection — `skill-router.test.ts`.
- Ambiguous design prompts must choose one deterministic domain — `skill-router.test.ts`.
- Hook output must respect hidden-context and instruction size limits — `runtime.test.ts`.
- A package without Skill resources must fail package verification — `package.test.ts`.
- A bundled install must not downgrade an existing newer extension — Rust installer test.

---

### Task 1: Add packaged design Skill resources and deterministic routing

**Status:** complete

**Files:**
- Create: `tools/figcraft-extension/skills/design-router.md`
- Create: `tools/figcraft-extension/skills/design-core.md`
- Create: `tools/figcraft-extension/skills/ui-design.md`
- Create: `tools/figcraft-extension/skills/mobile-design.md`
- Create: `tools/figcraft-extension/skills/landing-page.md`
- Create: `tools/figcraft-extension/skills/dashboard-design.md`
- Create: `tools/figcraft-extension/skills/poster-design.md`
- Create: `tools/figcraft-extension/skills/design-to-code.md`
- Create: `tools/figcraft-extension/src/skill-router.ts`
- Test: `tools/figcraft-extension/test/skill-router.test.ts`

**Interfaces:**
- `classifyDesignPrompt(text): DesignDomain | null`
- `loadDesignSkill(name): string`
- `designCoreInstructions(): string`
- `domainInstructions(domain): string`

Write RED tests for UI/mobile/landing/poster/design-to-code routing, non-design no-op, and deterministic precedence. Implement compact, concrete rules adapted to FigCraft's tools: inspect first; structure/content/style/verify; tokens, hierarchy, spacing, states, screenshot validation and save.

### Task 2: Register hooks and package Skill files

**Status:** complete

**Files:**
- Modify: `tools/figcraft-extension/codeg-extension.json`
- Modify: `tools/figcraft-extension/src/index.ts`
- Modify: `tools/figcraft-extension/scripts/build.mjs`
- Modify: `tools/figcraft-extension/scripts/verify-package.mjs`
- Modify: `tools/figcraft-extension/test/runtime.test.ts`
- Modify: `tools/figcraft-extension/test/package.test.ts`

Add `hooks:session` and `hooks:prompt` capabilities and hook contributions. Copy `skills/` into `dist/skills`. Register `session.open.before` with the compact router and `prompt.before` with the core workflow plus one routed domain guideline as hidden append. Ensure hook failures use `onError: pass`, prompt size stays within the host limits, and tool/frame/file behavior remains unchanged. Verify all eight Skill files are present and no forbidden strings/absolute paths appear.

### Task 3: Add trusted bundled-extension startup install

**Status:** complete

**Files:**
- Modify: `src-tauri/src/extensions/mod.rs`
- Modify: `src-tauri/crates/codeg-harness/src/harness/extensions/mod.rs` or a focused new installer helper
- Modify: `src-tauri/src/lib.rs`
- Modify: `src-tauri/src/bin/yoyocode_server.rs`
- Test: focused Rust extension installer/host tests

Add an idempotent host method that accepts a bundled package directory, previews it as a local directory source, and confirms only when the package is absent or newer than the installed version. Mark the bundled source as trusted/internal in the startup path and preserve user disablement; never downgrade. Call it before the normal extension startup activation sequence when a bundled resource path is configured.

### Task 4: Include the package in Tauri and release builds

**Status:** complete

**Files:**
- Modify: `src-tauri/tauri.conf.json`
- Modify: `.github/workflows/release.yml`
- Create/modify: release helper script for preparing the pinned `otools-figcraft` source if required
- Modify: package/release verification tests or workflow smoke steps

Build `tools/figcraft-extension/dist` before `tauri-action`, verify it with `node scripts/verify-package.mjs` and `yoyo-cli extension validate`, map it to `extensions/yoyocode.figcraft` in Tauri resources, and assert the packaged resource exists. Use the pinned public `otools-figcraft` source checkout at the repository-relative path; the installed artifact must contain the copied WASM and Skill files and must not require the source checkout.

### Task 5: Full verification and commit

**Status:** complete

Run targeted Vitest and TypeScript after Tasks 1–2, the focused Rust tests after Task 3, then the package validator, CLI validator, and release resource checks. Review the complete diff, commit the implementation as `feat(figcraft): bundle design skills and extension`.
