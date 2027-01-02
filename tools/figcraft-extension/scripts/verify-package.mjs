import { existsSync, readFileSync, readdirSync, statSync } from "node:fs"
import { isAbsolute, join, normalize, relative, resolve } from "node:path"
import { fileURLToPath } from "node:url"

const FORBIDDEN = [
  /__TAURI_INTERNALS__/i,
  /ardot\.tencent\.com/i,
  /X-WorkBuddy-Session-Id/i,
  /X-WorkBuddy-Welcome-Mode/i,
]
const TEXT_EXTENSIONS = new Set([".html", ".js", ".mjs", ".json", ".txt", ".css", ".map", ".md"])
const REQUIRED_SKILLS = [
  "design-router.md",
  "design-core.md",
  "ui-design.md",
  "mobile-design.md",
  "landing-page.md",
  "dashboard-design.md",
  "poster-design.md",
  "design-to-code.md",
]

function walk(dir, prefix = "") {
  const files = []
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const relativePath = prefix ? `${prefix}/${entry.name}` : entry.name
    const full = join(dir, entry.name)
    if (entry.isDirectory()) files.push(...walk(full, relativePath))
    else files.push(relativePath)
  }
  return files
}

function assertPackagePath(root, pathValue, label) {
  if (typeof pathValue !== "string" || isAbsolute(pathValue) || pathValue.includes("\\")) {
    throw new Error(`invalid manifest path: ${label}`)
  }
  const normalized = normalize(pathValue).replaceAll("\\", "/")
  if (normalized.startsWith("../") || normalized === "..") throw new Error(`invalid manifest path: ${label}`)
  if (!existsSync(join(root, normalized))) throw new Error(`manifest path missing: ${label}=${pathValue}`)
}

export function verifyPackage(distDir) {
  const root = resolve(distDir)
  if (!existsSync(root)) throw new Error(`package directory missing: ${root}`)
  const manifestPath = join(root, "codeg-extension.json")
  if (!existsSync(manifestPath)) throw new Error("missing codeg-extension.json")
  const manifest = JSON.parse(readFileSync(manifestPath, "utf8"))
  if (manifest.id !== "yoyocode.figcraft") throw new Error("invalid extension id")
  if (!existsSync(join(root, "dist", "index.js"))) throw new Error("missing dist/dist/index.js")
  const panel = manifest.contributes?.panels?.find((item) => item.id === "figcraft")
  if (!panel || panel.entry !== "ui/figcraft/index.html") throw new Error("invalid FigCraft frame entry")
  assertPackagePath(root, manifest.runtime?.main, "runtime.main")
  assertPackagePath(root, panel.entry, "figcraft panel entry")
  const tools = manifest.contributes?.tools
  if (!Array.isArray(tools) || tools.length !== 18) throw new Error(`expected 18 tools, got ${tools?.length ?? 0}`)
  const ids = new Set()
  for (const tool of tools) {
    if (typeof tool.id !== "string" || tool.input?.type !== "object") throw new Error(`invalid tool schema: ${tool.id}`)
    if (ids.has(tool.id)) throw new Error(`duplicate tool id: ${tool.id}`)
    ids.add(tool.id)
  }
  const skillFiles = REQUIRED_SKILLS.map((skill) => `skills/${skill}`)
  for (const skill of REQUIRED_SKILLS) {
    if (!existsSync(join(root, "skills", skill))) throw new Error(`missing FigCraft Skill resource: skills/${skill}`)
  }
  const wasmFiles = walk(join(root, "ui", "figcraft"), "ui/figcraft").filter((file) => file.endsWith(".wasm"))
  if (wasmFiles.length === 0) throw new Error("package has no FigCraft wasm asset")

  const absolutePathLeaks = []
  for (const relativePath of walk(root)) {
    const extension = relativePath.slice(relativePath.lastIndexOf("."))
    if (!TEXT_EXTENSIONS.has(extension)) continue
    const text = readFileSync(join(root, relativePath), "utf8")
    for (const pattern of FORBIDDEN) if (pattern.test(text)) absolutePathLeaks.push(`${relativePath}: forbidden bridge string`)
    const hasDrivePath = /[A-Za-z]:[\\/][^\\/\r\\n]{2,}[\\/]/.test(text)
    const hasUncPath = /\\(?:\?\\|[A-Za-z0-9._-]+\\)[A-Za-z0-9._ -]+(?:\\|\/)/.test(text)
    if (hasDrivePath || hasUncPath) absolutePathLeaks.push(`${relativePath}: absolute path`)
  }
  if (absolutePathLeaks.length) throw new Error(`forbidden or absolute path leaks: ${absolutePathLeaks.join("; ")}`)
  return { toolCount: tools.length, frameEntry: panel.entry, wasmFiles, skillFiles, absolutePathLeaks }
}

if (process.argv[1] && resolve(process.argv[1]) === resolve(fileURLToPath(import.meta.url))) {
  const dist = process.argv[2] ?? join(resolve(fileURLToPath(import.meta.url)), "..", "..", "dist")
  const report = verifyPackage(dist)
  console.log(`package verified: ${report.toolCount} tools, ${report.wasmFiles.length} wasm files, ${report.skillFiles.length} design skills`)
}

