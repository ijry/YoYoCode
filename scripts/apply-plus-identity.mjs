#!/usr/bin/env node
/**
 * PLUS 身份注入 —— 构建期改写，**不提交进 git**。
 *
 * 为什么是构建期而不是一个 patch 提交：`version` / `productName` 这些字段上游
 * 每次发版都会动，一旦在分支里 patch 它们，每次 rebase 必冲突，而且 rerere 也帮不上
 * （值每次都不一样）。放到构建期注入，git 历史里这些字段和上游逐位相同 —— 永久冲突面归零。
 *
 * 用法：
 *   node scripts/apply-plus-identity.mjs --iteration 1
 *   node scripts/apply-plus-identity.mjs --iteration 1 --version-mode safe
 *   node scripts/apply-plus-identity.mjs --check     # 只打印将要改成什么，不落盘
 */

import { execFileSync } from "node:child_process"
import { readFileSync, writeFileSync } from "node:fs"
import { resolve, dirname } from "node:path"
import { fileURLToPath } from "node:url"
import { createRequire } from "node:module"

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..")
const TAURI_CONF = resolve(ROOT, "src-tauri/tauri.conf.json")
const PKG_JSON = resolve(ROOT, "package.json")
const CARGO_TOML = resolve(ROOT, "src-tauri/Cargo.toml")

const PLUS_IDENTIFIER = "net.lingyun.yoyocode"
const PLUS_PRODUCT_NAME = "YoYoCode"

/**
 * 更新源必须换成 PLUS 自己的 release：否则 PLUS 会把自己自动更新成官方版 ——
 * plus 功能全丢，且 PLUS 写入的库官方版读不了（migration 门禁会拒，见
 * backup/core.rs 的 evaluate_compat）。
 *
 * `pubkey` 是 PLUS 自己的 minisign 公钥（私钥在
 * ~/Repos/xyito/config/codeg-plus/codeg-plus.key，口令为空，同时以
 * TAURI_SIGNING_PRIVATE_KEY / TAURI_SIGNING_PRIVATE_KEY_PASSWORD 两个 secret
 * 配在 ijry/YoYoCode）。更新包由 release.yml 用它签名，客户端用这把公钥
 * 验签 —— 私钥丢了 updater 就废了，换 key 必须同步改这里并重新发版。
 */
const PLUS_UPDATER_ENDPOINTS = [
  "https://github.com/ijry/YoYoCode/releases/latest/download/latest.json",
]
const PLUS_UPDATER_PUBKEY =
  "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEY5OTQ5NzFCOUM0RjA1NjIKUldSaUJVK2NHNWVVK1RSVnNpK2Q4am0zS1B3cnR1Sy91Mzd4UVl3OTJzTzhlSVM0VElaSk0wL04K"

function parseArgs(argv) {
  const args = {
    iteration: process.env.PLUS_ITERATION || "1",
    versionMode: "semver",
    check: false,
  }
  for (let i = 0; i < argv.length; i += 1) {
    const a = argv[i]
    if (a === "--iteration") args.iteration = argv[++i]
    else if (a === "--version-mode") args.versionMode = argv[++i]
    else if (a === "--check") args.check = true
    else if (a === "--server") args.server = true
    else if (a === "--help" || a === "-h") args.help = true
    else throw new Error(`未知参数：${a}`)
  }
  if (!/^(0|[1-9]\d*)$/.test(String(args.iteration))) {
    throw new Error(`--iteration 必须是正整数，收到：${args.iteration}`)
  }
  if (!["safe", "semver"].includes(args.versionMode)) {
    throw new Error(
      `--version-mode 只能是 safe | semver，收到：${args.versionMode}`
    )
  }
  return args
}

function readJson(path) {
  return JSON.parse(readFileSync(path, "utf8"))
}

function writeJson(path, value) {
  // 尾随换行，跟上游的 prettier 产物保持一致，避免无意义的 diff 噪音
  writeFileSync(path, `${JSON.stringify(value, null, 2)}\n`, "utf8")
}

/**
 * JSON.stringify 的短数组总是展开成多行，而上游的 tauri.conf.json 是 prettier
 * 格式（短数组内联）。写入后用仓库自带的 prettier 归一，让工作区 diff 只剩
 * 身份字段本身、不带格式噪声。prettier 不可用时保留 stringify 输出（仅多几行
 * 格式噪声，不影响正确性）。
 */
function prettierize(file) {
  try {
    const require = createRequire(import.meta.url)
    const bin = resolve(
      dirname(require.resolve("prettier/package.json")),
      "bin/prettier.cjs"
    )
    execFileSync(process.execPath, [bin, "--write", file], { stdio: "pipe" })
  } catch {
    console.log(
      "  （prettier 不可用，保留 stringify 输出，diff 会带几行格式噪声）"
    )
  }
}

/**
 * 注入前 tauri.conf.json 的 version 必须是纯 semver 三段（上游原样）。
 *
 * 默认 semver 模式会把 version 写成 `x.y.z-plus.N`；此时再跑一次就会拿它当基线算出
 * `x.y.z-plus.N-plus.N` —— 这道守卫专门挡这种重复注入。CI 每次从干净的 checkout 起跑
 * 不受影响；本地重复注入先 `git checkout` 还原 tauri.conf.json 再重跑。
 */
function assertPristineBaseVersion(version) {
  if (!/^\d+\.\d+\.\d+$/.test(version)) {
    throw new Error(
      `tauri.conf.json 的 version 不是纯三段 semver（读到 "${version}"）。` +
        `这通常意味着 semver 模式的注入已经跑过一次，请先 git checkout 还原再重跑。`
    )
  }
}

function main() {
  const args = parseArgs(process.argv.slice(2))
  if (args.help) {
    console.log(
      "用法: node scripts/apply-plus-identity.mjs [--iteration N] [--version-mode safe|semver] [--server] [--check]"
    )
    return
  }

  const conf = readJson(TAURI_CONF)
  const pkg = readJson(PKG_JSON)

  const baseVersion = conf.version
  assertPristineBaseVersion(baseVersion)

  const plusVersion = `${baseVersion}-plus.${args.iteration}`
  // semver 模式（默认）：tauri.conf 的 version 写成 `x.y.z-plus.N`。
  //
  // 为什么必须把 plus 迭代号写进 version：桌面端 tauri-plugin-updater 拿 latest.json 的
  // `version` 和编译进二进制的当前版本做 semver 比较（`release > current` 才算更新）。
  // safe 模式下两者恒为纯三段 `x.y.z`，plus.N 只活在 tag 里 —— 桌面端永远报告「已是
  // 最新」，迭代号再涨也检测不到。写成 semver 后 latest.json / 签名 / 二进制当前版本
  // 都带 plus.N，`plus.4 → plus.5` 才能被识别（见 update/version.rs 的排序测试）。
  //
  // Windows 只打 NSIS（MSI 因 tauri#14681 早已在 release.yml 跳过），ProductVersion
  // 不接受 prerelease 的顾虑不再适用，MSI 那条老约束已随 MSI 一起消失。
  //
  // safe 模式保留作逃生舱：`--version-mode safe` 让 version 回到纯三段（上游原样），
  // 代价是桌面端重新失去迭代号比较能力，仅在 semver 打包真出问题时临时使用。
  const injectedVersion =
    args.versionMode === "semver" ? plusVersion : baseVersion

  const changes = [
    [
      "src-tauri/tauri.conf.json  productName",
      conf.productName,
      PLUS_PRODUCT_NAME,
    ],
    [
      "src-tauri/tauri.conf.json  identifier ",
      conf.identifier,
      PLUS_IDENTIFIER,
    ],
    ["src-tauri/tauri.conf.json  version    ", conf.version, injectedVersion],
    [
      "src-tauri/tauri.conf.json  updater    ",
      JSON.stringify(conf.plugins?.updater?.endpoints ?? null),
      JSON.stringify(PLUS_UPDATER_ENDPOINTS),
    ],
  ]

  console.log(`PLUS 身份注入（--version-mode ${args.versionMode}）`)
  console.log(`  上游基线版本 : ${baseVersion}`)
  console.log(`  PLUS 版本标识: ${plusVersion}`)
  for (const [field, from, to] of changes) {
    console.log(`  ${field}: ${from} -> ${to}`)
  }

  // Server 不受 MSI 版本格式限制；Cargo 的运行版本必须与清单及签名的 PLUS tag 一致。
  let serverCargo
  if (args.server) {
    const cargo = readFileSync(CARGO_TOML, "utf8")
    // Workspace members inherit the version from `[workspace.package]`; the
    // root app package therefore has `version.workspace = true`. Update the
    // single workspace source when present, while keeping older standalone
    // manifests supported for the existing release-script callers.
    const packageVersions = [
      /(^\[workspace\.package\][\s\S]*?^version\s*=\s*")[^"]+("\s*$)/m,
      /(^\[package\][\s\S]*?^version\s*=\s*")[^"]+("\s*$)/m,
    ]
    const packageVersion = packageVersions.find((pattern) =>
      pattern.test(cargo)
    )
    if (!packageVersion) {
      throw new Error("src-tauri/Cargo.toml 中未找到 package.version")
    }
    serverCargo = cargo.replace(
      packageVersion,
      (_, before, after) => `${before}${plusVersion}${after}`
    )
    console.log(`  src-tauri/Cargo.toml  version: -> ${plusVersion}`)
  }

  if (args.check) {
    console.log("\n--check 模式：未写入任何文件。")
    // 供 CI 取用（即使 check 模式也输出，方便 tag 校验步骤复用）
    emitOutputs({ baseVersion, plusVersion, injectedVersion })
    return
  }

  conf.productName = PLUS_PRODUCT_NAME
  conf.mainBinaryName = PLUS_PRODUCT_NAME
  conf.identifier = PLUS_IDENTIFIER
  conf.version = injectedVersion
  conf.plugins = conf.plugins || {}
  conf.plugins.updater = {
    ...(conf.plugins.updater || {}),
    endpoints: PLUS_UPDATER_ENDPOINTS,
    pubkey: PLUS_UPDATER_PUBKEY,
  }

  // 没有自有更新源时不产出 updater 产物 —— 否则 CI 会为了签名去找不存在的私钥而失败。
  conf.bundle = conf.bundle || {}
  if (PLUS_UPDATER_ENDPOINTS.length === 0) {
    conf.bundle.createUpdaterArtifacts = false
    console.log(
      "  src-tauri/tauri.conf.json  createUpdaterArtifacts: true -> false（无自有更新源）"
    )
  }

  // 本地/无证书构建默认 ad-hoc（signingIdentity: "-"）。release.yml 在
  // macOS job 里设置 APPLE_SIGNING_IDENTITY，Tauri 会用该环境变量覆盖这里的
  // "-"，改用长期自签 Code Signing 证书，避免 TCC 绑定到单次构建的 cdhash。
  conf.bundle.macOS = { ...(conf.bundle.macOS || {}), signingIdentity: "-" }
  console.log(
    '  src-tauri/tauri.conf.json  macOS.signingIdentity: -> "-"（ad-hoc）'
  )

  writeJson(TAURI_CONF, conf)
  prettierize(TAURI_CONF)

  // package.json 的 version 与 tauri.conf 保持一致：release.yml 那类
  // 「tag 是否等于 app version」的校验会读它。
  pkg.version = injectedVersion
  writeJson(PKG_JSON, pkg)
  prettierize(PKG_JSON)

  if (serverCargo !== undefined) writeFileSync(CARGO_TOML, serverCargo, "utf8")

  console.log("\n已写入 src-tauri/tauri.conf.json 与 package.json。")
  emitOutputs({ baseVersion, plusVersion, injectedVersion })
}

/** 把算出来的版本号透给 GitHub Actions 后续步骤。 */
function emitOutputs({ baseVersion, plusVersion, injectedVersion }) {
  const out = process.env.GITHUB_OUTPUT
  if (!out) return
  writeFileSync(
    out,
    `base_version=${baseVersion}\nplus_version=${plusVersion}\ninjected_version=${injectedVersion}\n`,
    { flag: "a" }
  )
}

main()
