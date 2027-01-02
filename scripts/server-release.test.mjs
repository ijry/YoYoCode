import assert from "node:assert/strict"
import { spawnSync } from "node:child_process"
import {
  cpSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs"
import { tmpdir } from "node:os"
import { dirname, join, resolve } from "node:path"
import { fileURLToPath } from "node:url"
import test from "node:test"
import { parse } from "yaml"

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..")
const workflow = parse(
  readFileSync(join(root, ".github/workflows/release.yml"), "utf8")
)
const server = workflow.jobs["build-server"]
const desktop = workflow.jobs["build-tauri"]
const rustTests = parse(
  readFileSync(join(root, ".github/workflows/test.yml"), "utf8")
).jobs.rust

test("desktop and server releases require the bundled FigCraft extension", () => {
  assert.ok(desktop.needs.includes("figcraft-extension"), "desktop build must wait for FigCraft")
  assert.ok(server.needs.includes("figcraft-extension"), "server package must wait for FigCraft")
  const download = desktop.steps.find((step) => step.name === "Download bundled FigCraft extension")
  assert.ok(download, "desktop build must download the bundled extension")
  assert.match(download.with?.path ?? "", /tools\/figcraft-extension\/dist/)
  const config = JSON.parse(readFileSync(join(root, "src-tauri/tauri.conf.json"), "utf8"))
  assert.equal(config.bundle.resources["../tools/figcraft-extension/dist"], "extensions/yoyocode.figcraft/")
})

test("Linux speech package verification follows the injected product name", () => {
  const verification = desktop.steps.find(
    (step) => step.name === "Verify the speech engine in the Linux packages"
  )
  assert.ok(verification, "release must inspect the packaged speech engine")
  assert.match(verification.run ?? "", /product_name=.*tauri\.conf\.json/)
  assert.match(
    verification.run ?? "",
    /\$1\/usr\/lib\/\$product_name\/yoyocode-speech/
  )
})

test("release drafts use the versioned release notes document", () => {
  const createDraft = workflow.jobs["create-draft-release"].steps.find(
    (step) => step.name === "Create or reuse draft release"
  )
  assert.ok(createDraft, "release workflow must create its draft")
  assert.match(
    createDraft.with?.script ?? "",
    /"docs",\s+"releasing",\s+`\$\{tag\}\.md`/
  )
})

test("Rust media tests provision a subtitle-capable FFmpeg on every test OS", () => {
  const macosTools = rustTests.steps.find(
    (entry) => entry.name === "Setup macOS FFmpeg media environment"
  )
  assert.ok(macosTools, "macOS media tests need a libass-enabled FFmpeg")
  assert.equal(
    macosTools.uses,
    "mamba-org/setup-micromamba@v3",
    "macOS media tests must use the conda-forge build"
  )
  assert.match(macosTools.with?.["create-args"] ?? "", /ffmpeg/)

  const mediaChecks = rustTests.steps.filter(
    (entry) => entry.name?.includes("FFmpeg") && entry.run
  )
  assert.ok(mediaChecks.length >= 2, "each media runner needs a tool check")
  for (const step of mediaChecks) {
    assert.match(
      step.run ?? "",
      /(?:ffmpeg -version|& \$ffmpeg\.FullName -version)/
    )
    assert.match(
      step.run ?? "",
      /(?:ffprobe -version|& \$ffprobe\.FullName -version)/
    )

    assert.match(step.run ?? "", /(?:-filters|subtitles)/)
    assert.match(step.run ?? "", /subtitles/)
  }
})

function scratch(t) {
  const dir = mkdtempSync(join(tmpdir(), "yoyocode-server-test-"))
  t.after(() => rmSync(dir, { recursive: true, force: true }))
  return dir
}

function run(command, args, cwd, env = {}) {
  const result = spawnSync(command, args, {
    cwd,
    encoding: "utf8",
    env: { ...process.env, GITHUB_OUTPUT: "", ...env },
  })
  assert.equal(result.error, undefined)
  assert.equal(result.status, 0, result.stdout + result.stderr)
  return result.stdout
}

function identityFixture(t) {
  const dir = scratch(t)
  mkdirSync(join(dir, "scripts"))
  mkdirSync(join(dir, "src-tauri"))
  cpSync(
    join(root, "scripts/apply-plus-identity.mjs"),
    join(dir, "scripts/apply-plus-identity.mjs")
  )
  for (const file of ["package.json", "src-tauri/tauri.conf.json"]) {
    const value = JSON.parse(readFileSync(join(root, file), "utf8"))
    value.version = "0.42.0"
    writeFileSync(join(dir, file), JSON.stringify(value))
  }
  writeFileSync(
    join(dir, "src-tauri/Cargo.toml"),
    '[package]\nname = "codeg"\nversion = "0.42.0"\n\n[dependencies]\nserde = { version = "1" }\n'
  )
  return dir
}

test("desktop identity writes the full PLUS version by default so updaters see iterations", (t) => {
  const dir = identityFixture(t)
  const args = [
    "scripts/apply-plus-identity.mjs",
    "--check",
    "--iteration",
    "10",
  ]
  // --check must not touch disk, so a later real injection still sees a pristine base.
  run(process.execPath, args, dir)
  assert.equal(
    JSON.parse(readFileSync(join(dir, "src-tauri/tauri.conf.json"))).version,
    "0.42.0"
  )
  run(
    process.execPath,
    ["scripts/apply-plus-identity.mjs", "--iteration", "10"],
    dir
  )
  assert.equal(
    JSON.parse(readFileSync(join(dir, "src-tauri/tauri.conf.json"))).version,
    "0.42.0-plus.10"
  )
  assert.equal(
    JSON.parse(readFileSync(join(dir, "package.json"))).version,
    "0.42.0-plus.10"
  )
  // Desktop injection leaves Cargo.toml alone; only --server writes it.
  assert.match(
    readFileSync(join(dir, "src-tauri/Cargo.toml"), "utf8"),
    /version = "0\.42\.0"/
  )
})

test("desktop identity names the YoYoCode main executable and keeps a legacy migration hook", (t) => {
  const dir = identityFixture(t)
  run(
    process.execPath,
    ["scripts/apply-plus-identity.mjs", "--iteration", "1"],
    dir
  )
  const conf = JSON.parse(
    readFileSync(join(dir, "src-tauri/tauri.conf.json"), "utf8")
  )
  assert.equal(conf.productName, "YoYoCode")
  assert.equal(conf.mainBinaryName, "YoYoCode")
  assert.deepEqual(conf.plugins.updater.endpoints, [
    "https://github.com/ijry/YoYoCode/releases/latest/download/latest.json",
  ])
  assert.equal(
    conf.plugins.updater.pubkey,
    "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEY5OTQ5NzFCOUM0RjA1NjIKUldSaUJVK2NHNWVVK1RSVnNpK2Q4am0zS1B3cnR1Sy91Mzd4UVl3OTJzTzhlSVM0VElaSk0wL04K"
  )

  const hook = readFileSync(
    join(root, "src-tauri/windows/installer-hooks.nsh"),
    "utf8"
  )
  assert.match(hook, /CODEG_LEGACY_MAINBINARYNAME/)
  assert.match(hook, /codeg\.exe/)
  assert.match(hook, /CODEG_REMOVE_LEGACY_APP/)

  const installer = readFileSync(join(root, "install.ps1"), "utf8")
  assert.match(installer, /YoYoCode\.exe/)
  assert.match(installer, /codeg\.exe/)

  const unixInstaller = readFileSync(join(root, "install.sh"), "utf8")
  assert.match(unixInstaller, /\*\/YoYoCode\.app\/Contents\/MacOS\/\*/)
  assert.match(unixInstaller, /\*\/codeg\.app\/Contents\/MacOS\/\*/)
})
test("safe mode remains an explicit escape hatch back to a pure three-part version", (t) => {
  const dir = identityFixture(t)
  run(
    process.execPath,
    [
      "scripts/apply-plus-identity.mjs",
      "--version-mode",
      "safe",
      "--iteration",
      "10",
    ],
    dir
  )
  assert.equal(
    JSON.parse(readFileSync(join(dir, "src-tauri/tauri.conf.json"))).version,
    "0.42.0"
  )
})

test("server identity uses the full PLUS version and is idempotent only via --check", (t) => {
  const dir = identityFixture(t)
  const args = [
    "scripts/apply-plus-identity.mjs",
    "--server",
    "--check",
    "--iteration",
    "10",
  ]
  run(process.execPath, args, dir)
  assert.match(
    readFileSync(join(dir, "src-tauri/Cargo.toml"), "utf8"),
    /version = "0\.42\.0"/
  )
  run(
    process.execPath,
    ["scripts/apply-plus-identity.mjs", "--server", "--iteration", "10"],
    dir
  )
  const cargo = readFileSync(join(dir, "src-tauri/Cargo.toml"), "utf8")
  assert.match(cargo, /version = "0\.42\.0-plus\.10"/)
  assert.match(cargo, /serde = \{ version = "1" \}/)
})

test("server identity updates the inherited workspace package version", (t) => {
  const dir = identityFixture(t)
  const manifest = `[workspace]
members = ["."]

[workspace.package]
version = "0.42.0"
edition = "2021"
authors = ["feitao"]

[package]
name = "codeg"
version.workspace = true
edition.workspace = true
authors.workspace = true
`
  writeFileSync(join(dir, "src-tauri/Cargo.toml"), manifest)

  const result = spawnSync(
    process.execPath,
    ["scripts/apply-plus-identity.mjs", "--server", "--iteration", "10"],
    { cwd: dir, encoding: "utf8" }
  )
  assert.equal(result.status, 0, result.stderr)
  assert.match(
    readFileSync(join(dir, "src-tauri/Cargo.toml"), "utf8"),
    /\[workspace\.package\][\s\S]*?version = "0\.42\.0-plus\.10"/
  )
  assert.match(
    readFileSync(join(dir, "src-tauri/Cargo.toml"), "utf8"),
    /version\.workspace = true/
  )
})

test("installers only manage the YoYoCode speech engine", () => {
  const read = (file) => readFileSync(join(root, file), "utf8")
  const windows = read("install.ps1")
  const desktop = read("src-tauri/windows/installer-hooks.nsh")
  const unix = read("install.sh")
  assert.ok(windows.includes('Get-RunningFrom "yoyocode-speech"'))
  assert.ok(desktop.includes('$5 == "yoyocode-speech.exe"'))
  assert.ok(unix.includes('chmod +x "$_speech_staged/yoyocode-speech"'))
  for (const script of [windows, desktop, unix]) {
    assert.doesNotMatch(script, /\bcodeg-speech\b/)
  }
})

test("macOS release declares microphone use and signs the main app for audio input", () => {
  const { entitlements, files } = JSON.parse(
    readFileSync(join(root, "src-tauri/tauri.macos.conf.json"), "utf8")
  ).bundle.macOS
  assert.match(
    readFileSync(join(root, "src-tauri/Info.plist"), "utf8"),
    /<key>NSMicrophoneUsageDescription<\/key>\s*<string>\s*[^<\s][^<]*<\/string>/
  )

  const macosBuilds = desktop.steps.filter((entry) =>
    entry.name?.startsWith("Build, sign, and upload to draft release (macOS")
  )
  assert.ok(macosBuilds.length >= 1, "macOS release needs its build passes")
  for (const macosBuild of macosBuilds) {
    const configPath = macosBuild.with.args.match(/--config\s+(\S+)/)?.[1]
    assert.ok(configPath, "macOS release needs a signing configuration")
    const { bundle } = JSON.parse(readFileSync(join(root, configPath), "utf8"))
    assert.deepEqual(bundle.externalBin, [], "sidecars are signed separately")
    assert.equal(
      files["Resources/yoyocode-speech-NOTICE.md"],
      "apps/codeg-speech/NOTICE.md"
    )
    for (const name of ["yoyocode-mcp", "yoyo-cli", "yoyocode-speech"]) {
      assert.ok(
        bundle.macOS.files[`MacOS/${name}`],
        `${name} must remain beside the main executable`
      )
    }
    const entitlementPlist = readFileSync(
      join(root, "src-tauri", bundle.macOS.entitlements ?? entitlements),
      "utf8"
    )
    assert.match(
      entitlementPlist,
      /<key>com\.apple\.security\.device\.audio-input<\/key>\s*<true\s*\/>/
    )
    assert.equal(entitlementPlist.match(/<key>/g)?.length, 1)
  }
})

test("macOS release builds each architecture in its own Intel runner job", () => {
  const appleEntries = desktop.strategy.matrix.include.filter((entry) =>
    entry.target.includes("apple-darwin")
  )
  assert.deepEqual(appleEntries.map((entry) => entry.target).sort(), [
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
  ])
  for (const entry of appleEntries) assert.equal(entry.runner, "macos-26-intel")
  const toolchain = desktop.steps.find(
    (entry) => entry.name === "Install Rust stable"
  )
  assert.equal(toolchain.with.targets, "${{ matrix.target }}")
  const buildPasses = desktop.steps.filter(
    (entry) =>
      entry.uses === "tauri-apps/tauri-action@v0.6.1" &&
      entry.with?.args?.includes(
        "--config src-tauri/macos/tauri.release.conf.json"
      )
  )
  assert.equal(buildPasses.length, appleEntries.length)
  for (const entry of appleEntries) {
    const pass = buildPasses.find(
      (step) => step.if === `matrix.target == '${entry.target}'`
    )
    assert.ok(pass, `a build pass for ${entry.target}`)
    assert.ok(pass.with.args.includes(`--target ${entry.target} `))
    assert.equal(pass.env.CODEG_SKIP_SIDECAR, "1")
    assert.equal(pass.env.CC_aarch64_apple_darwin, "clang")
    assert.equal(pass.env.CXX_aarch64_apple_darwin, "clang++")
    assert.equal(pass.env.CC_x86_64_apple_darwin, "clang")
    assert.equal(pass.env.CXX_x86_64_apple_darwin, "clang++")
    assert.equal(
      pass.env.APPLE_SIGNING_IDENTITY,
      "${{ vars.YOYOCODE_MACOS_SIGNING_IDENTITY }}"
    )
  }
})

test("macOS release imports its fixed self-signed identity from the release environment", () => {
  assert.equal(desktop.environment?.name, "release")
  const prepare = desktop.steps.find(
    (entry) => entry.name === "Prepare fixed macOS code-signing identity"
  )
  assert.ok(prepare, "macOS release must import the fixed signing identity")
  assert.equal(prepare.if, "contains(matrix.target, 'apple-darwin')")
  assert.equal(
    prepare.env.APPLE_SIGNING_IDENTITY,
    "${{ vars.YOYOCODE_MACOS_SIGNING_IDENTITY }}"
  )
  assert.equal(
    prepare.env.YOYOCODE_MACOS_SIGNING_P12_BASE64,
    "${{ secrets.YOYOCODE_MACOS_SIGNING_P12_BASE64 }}"
  )
  assert.equal(
    prepare.env.YOYOCODE_MACOS_SIGNING_P12_PASSWORD,
    "${{ secrets.YOYOCODE_MACOS_SIGNING_P12_PASSWORD }}"
  )
  assert.match(prepare.run, /base64\.b64decode/)
  assert.match(prepare.run, /security create-keychain/)
  assert.match(
    prepare.run,
    /security import "\$p12" -k "\$keychain" -P "\$YOYOCODE_MACOS_SIGNING_P12_PASSWORD"/
  )
  assert.match(prepare.run, /security set-key-partition-list/)
  assert.match(
    prepare.run,
    /security find-certificate -c "\$APPLE_SIGNING_IDENTITY" "\$keychain"/
  )
  assert.match(prepare.run, /YOYOCODE_MACOS_SIGNING_KEYCHAIN=/)
  assert.match(prepare.run, /GITHUB_ENV/)
})

test("macOS helper uses the fixed identity and has a non-cdhash designated requirement", () => {
  const sign = desktop.steps.find(
    (entry) =>
      entry.name ===
      "Sign the computer-use helper app with fixed identity (macOS)"
  )
  assert.ok(sign, "the staged helper must be re-signed before bundling")
  assert.equal(sign.if, "contains(matrix.target, 'apple-darwin')")
  assert.equal(
    sign.env.APPLE_SIGNING_IDENTITY,
    "${{ vars.YOYOCODE_MACOS_SIGNING_IDENTITY }}"
  )
  assert.match(sign.run, /codesign --force --sign "\$APPLE_SIGNING_IDENTITY"/)
  assert.match(sign.run, /--identifier net\.lingyun\.yoyocode\.computer-helper/)
  assert.match(sign.run, /codesign -d -r- "\$helper_app"/)
  assert.match(sign.run, /cdhash H/)
  assert.match(sign.run, /identifier "net\.lingyun\.yoyocode\.computer-helper"/)
  assert.doesNotMatch(sign.run, /--timestamp/)
  assert.doesNotMatch(sign.run, /--options runtime/)
})

test("macOS release cleanup restores keychains and removes temporary signing material", () => {
  const cleanup = desktop.steps.find(
    (entry) => entry.name === "Delete macOS signing keychain"
  )
  assert.ok(cleanup)
  assert.match(cleanup.if, /always\(\)/)
  assert.match(cleanup.run, /security default-keychain -s/)
  assert.match(cleanup.run, /security list-keychains -d user -s/)
  assert.match(cleanup.run, /security delete-keychain/)
  assert.match(cleanup.run, /rm -f/)
})

test("macOS trust-anchor steps use only YOYOCODE_COMPUTER_* variables", () => {
  const pin = desktop.steps.find(
    (entry) => entry.name === "Pin computer-use trust anchors (macOS)"
  )
  assert.ok(pin)
  assert.match(pin.run, /YOYOCODE_COMPUTER_PEER_REQUIREMENT=/)
  assert.match(pin.run, /YOYOCODE_COMPUTER_HELPER_REQUIREMENT=/)
  assert.match(pin.run, /YOYOCODE_COMPUTER_TEAM_ID=/)
  assert.doesNotMatch(pin.run, /CODEG_COMPUTER_/)

  const verify = desktop.steps.find(
    (entry) => entry.name === "Verify computer-use signing and symbols (macOS)"
  )
  assert.ok(verify)
  assert.match(verify.run, /YOYOCODE_COMPUTER_PEER_REQUIREMENT/)
  assert.match(verify.run, /YOYOCODE_COMPUTER_HELPER_REQUIREMENT/)
  assert.doesNotMatch(verify.run, /CODEG_COMPUTER_/)
})

test("macOS release stages sidecars at their configured bundle source paths", (t) => {
  const step = desktop.steps.find(
    (entry) => entry.name === "Stage signed macOS sidecars"
  )
  assert.ok(step)
  assert.equal(step.if, "contains(matrix.target, 'apple-darwin')")
  assert.equal(step.env.BUILD_TARGET, "${{ matrix.target }}")
  const macosBuilds = desktop.steps.filter((entry) =>
    entry.name?.startsWith("Build, sign, and upload to draft release (macOS")
  )
  const configPath = macosBuilds[0].with.args.match(/--config\s+(\S+)/)[1]
  const { bundle } = JSON.parse(readFileSync(join(root, configPath), "utf8"))
  for (const target of ["aarch64-apple-darwin", "x86_64-apple-darwin"]) {
    const dir = scratch(t)
    const bins = join(dir, "src-tauri/binaries")
    mkdirSync(bins, { recursive: true })
    for (const name of [
      "yoyocode-mcp",
      "yoyocode-computer-helper",
      "yoyo-cli",
      "yoyocode-speech",
    ]) {
      writeFileSync(join(bins, `${name}-${target}`), `${target}:${name}`)
    }
    // Only replace the unavailable macOS signing/inspection binaries and the
    // pnpm runner (the scratch dir has no manifest). Run the actual workflow
    // copy commands, then inspect the files the bundler will consume.
    const script =
      [
        'codesign() { printf "%s\\n" "$*" >> signatures.log; }',
        'pnpm() { printf "%s\\n" "$*" >> pnpm.log; }',
        "lipo() { echo x86_64; }",
        step.run,
      ].join("\n") + "\n"
    run("bash", ["-e", "-c", script], dir, { BUILD_TARGET: target })
    for (const name of ["yoyocode-mcp", "yoyo-cli", "yoyocode-speech"]) {
      const source = bundle.macOS.files[`MacOS/${name}`]
      assert.ok(source, `missing bundle source for ${name}`)
      assert.equal(
        readFileSync(join(dir, "src-tauri", source), "utf8"),
        `${target}:${name}`
      )
    }
    const signatures = readFileSync(join(dir, "signatures.log"), "utf8")
      .trim()
      .split(/\r?\n/)
    assert.deepEqual(signatures, [
      "--force --options runtime --sign - src-tauri/binaries/macos-release/yoyocode-mcp",
      "--force --options runtime --sign - src-tauri/binaries/macos-release/yoyo-cli",
      "--force --options runtime --sign - src-tauri/binaries/macos-release/yoyocode-speech",
    ])
  }
})

test("macOS bundle gate verifies fixed signing and every architecture", () => {
  const gate = desktop.steps.find(
    (entry) => entry.name === "Verify macOS bundle (fixed signing)"
  )
  assert.ok(gate)
  // Every matrix job checks the bundle it built against its own target.
  assert.equal(gate.if, "contains(matrix.target, 'apple-darwin')")
  assert.equal(
    gate.env.APPLE_SIGNING_IDENTITY,
    "${{ vars.YOYOCODE_MACOS_SIGNING_IDENTITY }}"
  )
  assert.ok(gate.run.includes("for gate_target in ${{ matrix.target }}; do"))
  assert.match(gate.run, /Authority=\$APPLE_SIGNING_IDENTITY/)
  assert.match(gate.run, /cdhash H/)
  assert.match(gate.run, /identifier "net\.lingyun\.yoyocode"/)
  assert.match(gate.run, /identifier "net\.lingyun\.yoyocode\.computer-helper"/)
  // Cross-compiled builds prove the executable carries only x86_64 code.
  assert.match(gate.run, /lipo -archs "\$app\/Contents\/MacOS\/\$BIN"/)
  assert.match(gate.run, /x86_64-apple-darwin\)\s+want_arch="x86_64"/)
})

test("desktop CI injects the PLUS version with semver mode", () => {
  const step = desktop.steps.find(
    (entry) => entry.name === "Apply PLUS identity"
  )
  assert.ok(step, "desktop build needs the identity injection step")
  assert.match(step.run, /--version-mode semver/)
  assert.match(step.run, /--iteration/)
})

test("server identity rejects a noncanonical PLUS iteration", (t) => {
  const dir = identityFixture(t)
  const result = spawnSync(
    process.execPath,
    ["scripts/apply-plus-identity.mjs", "--server", "--iteration", "01"],
    { cwd: dir, encoding: "utf8" }
  )
  assert.notEqual(result.status, 0)
  assert.match(result.stderr, /iteration/)
})

test("CI packages one asset with a matching root and unchanged executables", (t) => {
  const dir = scratch(t)
  const matrix = server.strategy.matrix.include.find(
    (entry) => entry.target === "x86_64-unknown-linux-gnu"
  )
  assert.equal(matrix.artifact, "yoyocode-server-linux-x64")
  const bins = [
    "yoyocode-server",
    "yoyocode-mcp",
    "yoyocode-computer-helper",
    "yoyo-cli",
  ]
  const binDir = join(dir, "src-tauri/target", matrix.target, "release")
  mkdirSync(binDir, { recursive: true })
  for (const bin of bins) writeFileSync(join(binDir, bin), "fixture")
  mkdirSync(join(dir, "artifacts/yoyocode-speech"), { recursive: true })
  writeFileSync(
    join(dir, "artifacts/yoyocode-speech/yoyocode-speech"),
    "fixture engine"
  )
  writeFileSync(
    join(dir, "artifacts/yoyocode-speech/libtranscribe.so"),
    "fixture lib"
  )
  mkdirSync(join(dir, "out"))
  writeFileSync(join(dir, "out/index.html"), "fixture frontend")
  mkdirSync(join(dir, "tools/figcraft-extension/dist/skills"), { recursive: true })
  writeFileSync(join(dir, "tools/figcraft-extension/dist/codeg-extension.json"), "{}")
  writeFileSync(join(dir, "tools/figcraft-extension/dist/skills/design-core.md"), "fixture skill")
  const step = server.steps.find((entry) => entry.name === "Package (Unix)")
  const script = step.run.replace(
    /\$\{\{ matrix\.(\w+) \}\}/g,
    (_, key) => matrix[key]
  )
  run("bash", ["-e", "-c", script], dir)
  const name = matrix.artifact
  const entries = run("tar", ["tzf", `dist/${name}.tar.gz`], dir)
    .trim()
    .split(/\r?\n/)
  for (const bin of bins) assert.ok(entries.includes(`${name}/${bin}`))
  assert.ok(entries.includes(`${name}/web/index.html`))
  assert.ok(entries.includes(`${name}/web/extensions/yoyocode.figcraft/codeg-extension.json`))
  assert.ok(entries.includes(`${name}/web/extensions/yoyocode.figcraft/skills/design-core.md`))
  assert.ok(entries.includes(`${name}/yoyocode-speech/yoyocode-speech`))
  assert.ok(entries.includes(`${name}/yoyocode-speech/libtranscribe.so`))
  assert.ok(entries.every((entry) => entry.startsWith(`${name}/`)))
  const dockerDownloads = workflow.jobs["build-docker"].steps
    .filter((entry) => entry.uses === "actions/download-artifact@v4")
    .map((entry) => entry.with.name)
  assert.deepEqual(dockerDownloads, [
    "yoyocode-server-linux-x64",
    "yoyocode-server-linux-arm64",
  ])
})

test(
  "Windows CI packages one asset root",
  { skip: process.platform !== "win32" },
  (t) => {
    const dir = scratch(t)
    const matrix = server.strategy.matrix.include.find(
      (entry) => entry.target === "x86_64-pc-windows-msvc"
    )
    const binDir = join(dir, "src-tauri/target", matrix.target, "release")
    mkdirSync(binDir, { recursive: true })
    for (const bin of [
      "yoyocode-server",
      "yoyocode-mcp",
      "yoyocode-computer-helper",
      "yoyo-cli",
    ]) {
      writeFileSync(join(binDir, `${bin}.exe`), "fixture")
    }
    mkdirSync(join(dir, "artifacts/yoyocode-speech"), { recursive: true })
    writeFileSync(
      join(dir, "artifacts/yoyocode-speech/yoyocode-speech.exe"),
      "fixture engine"
    )
    writeFileSync(
      join(dir, "artifacts/yoyocode-speech/ggml.dll"),
      "fixture lib"
    )
    mkdirSync(join(dir, "out"))
    writeFileSync(join(dir, "out/index.html"), "fixture frontend")
  mkdirSync(join(dir, "tools/figcraft-extension/dist/skills"), { recursive: true })
  writeFileSync(join(dir, "tools/figcraft-extension/dist/codeg-extension.json"), "{}")
  writeFileSync(join(dir, "tools/figcraft-extension/dist/skills/design-core.md"), "fixture skill")
    const step = server.steps.find(
      (entry) => entry.name === "Package (Windows)"
    )
    const script = step.run.replace(
      /\$\{\{ matrix\.(\w+) \}\}/g,
      (_, key) => matrix[key]
    )
    writeFileSync(
      join(dir, "package.ps1"),
      `$ErrorActionPreference = 'Stop'\n${script}\n
    $name = 'yoyocode-server-windows-x64'
    Expand-Archive -Path "dist/$name.zip" -DestinationPath "check/$name"
    foreach ($leaf in @('yoyocode-server.exe', 'yoyocode-mcp.exe', 'yoyocode-computer-helper.exe', 'yoyo-cli.exe', 'yoyocode-speech/yoyocode-speech.exe', 'yoyocode-speech/ggml.dll', 'web/index.html', 'web/extensions/yoyocode.figcraft/codeg-extension.json', 'web/extensions/yoyocode.figcraft/skills/design-core.md')) {
      if (-not (Test-Path "check/$name/$name/$leaf")) { throw "Missing $name/$leaf" }
    }
  `
    )
    run(
      "powershell.exe",
      ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "package.ps1"],
      dir
    )
  }
)

test("server manifest announces the same PLUS tag used for signatures", (t) => {
  const dir = scratch(t)
  const step = server.steps.find(
    (entry) => entry.name === "Generate server update manifest"
  )
  assert.ok(step, "server needs its own full-version manifest")
  const script = step.run.replace(/gh release upload[^\n]*/g, ":")
  mkdirSync(join(dir, "dist"))
  run("bash", ["-e", "-c", script], dir, {
    TAG: "v0.42.0-plus.10",
  })
  const manifest = JSON.parse(
    readFileSync(join(dir, "dist/server-latest.json"), "utf8")
  )
  assert.equal(manifest.version, "0.42.0-plus.10")
  assert.ok(Number.isFinite(Date.parse(manifest.pub_date)))
})
