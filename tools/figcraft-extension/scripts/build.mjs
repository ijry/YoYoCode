import {
  cpSync,
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs"
import { dirname, join, resolve } from "node:path"
import { fileURLToPath } from "node:url"
import { createRequire } from "node:module"
import { spawnFileSync } from "node:child_process"

const PACKAGE_DIR = resolve(dirname(fileURLToPath(import.meta.url)), "..")
const require = createRequire(import.meta.url)

function readManifest(packageDir) {
  const file = join(packageDir, "codeg-extension.json")
  if (!existsSync(file)) throw new Error(`manifest missing: ${file}`)
  return JSON.parse(readFileSync(file, "utf8"))
}

function requireFile(file, label) {
  if (!existsSync(file)) throw new Error(`${label}: ${file}`)
}

function buildRuntime(packageDir, outDir, source) {
  const esbuild = require("esbuild")
  const output = join(outDir, "dist", "index.js")
  mkdirSync(dirname(output), { recursive: true })
  esbuild.buildSync({
    entryPoints: [source],
    outfile: output,
    bundle: true,
    platform: "node",
    format: "cjs",
    target: "node20",
    logLevel: "silent",
  })
}

function buildPackage(options = {}) {
  const packageDir = resolve(options.packageDir ?? PACKAGE_DIR)
  const figcraftRoot = options.figcraftRoot ?? process.env.FIGCRAFT_ROOT
  if (!figcraftRoot) throw new Error("FIGCRAFT_ROOT is required")
  const root = resolve(figcraftRoot)
  const manifest = readManifest(packageDir)
  const runtimeSource = join(packageDir, "src", "index.ts")
  requireFile(runtimeSource, "runtime entry source missing: src/index.ts")
  for (const panel of manifest.contributes?.panels ?? []) {
    if (panel.ui !== "frame" || typeof panel.entry !== "string") continue
    requireFile(join(packageDir, "src", panel.entry), `frame entry source missing: src/${panel.entry}`)
  }
  requireFile(join(root, "plugin.json"), "FigCraft plugin.json missing")
  requireFile(join(root, "dist"), "FigCraft dist missing")

  const outDir = join(packageDir, "dist")
  rmSync(outDir, { recursive: true, force: true })
  mkdirSync(outDir, { recursive: true })
  for (const file of ["codeg-extension.json", "README.md"]) {
    requireFile(join(packageDir, file), `package file missing: ${file}`)
    cpSync(join(packageDir, file), join(outDir, file))
  }
  buildRuntime(packageDir, outDir, runtimeSource)
  for (const panel of manifest.contributes?.panels ?? []) {
    if (panel.ui !== "frame" || typeof panel.entry !== "string") continue
    const source = join(packageDir, "src", panel.entry)
    const target = join(outDir, panel.entry)
    mkdirSync(dirname(target), { recursive: true })
    cpSync(source, target)
  }
  const figcraftTarget = join(outDir, "ui", "figcraft")
  mkdirSync(figcraftTarget, { recursive: true })
  cpSync(join(root, "dist"), figcraftTarget, { recursive: true })
  const files = []
  const walk = (dir, prefix = "") => {
    for (const entry of require("node:fs").readdirSync(dir, { withFileTypes: true })) {
      const relative = prefix ? `${prefix}/${entry.name}` : entry.name
      if (entry.isDirectory()) walk(join(dir, entry.name), relative)
      else if (entry.name !== "package.json") files.push(relative)
    }
  }
  walk(outDir)
  writeFileSync(join(outDir, "package.json"), `${JSON.stringify({ name: "@yoyocode/figcraft-extension", version: manifest.version, files: files.sort() }, null, 2)}\n`)
  return { outDir }
}

if (process.argv[1] && resolve(process.argv[1]) === resolve(fileURLToPath(import.meta.url))) {
  const root = process.env.FIGCRAFT_ROOT
  if (process.argv.includes("--build-figcraft")) {
    if (!root) throw new Error("FIGCRAFT_ROOT is required")
    const script = join(resolve(root), "scripts", "build-wasm.mjs")
    spawnFileSync(process.execPath, [script], { cwd: resolve(root), stdio: "inherit" })
  }
  buildPackage({ packageDir: PACKAGE_DIR, figcraftRoot: root })
}

export { buildPackage }
