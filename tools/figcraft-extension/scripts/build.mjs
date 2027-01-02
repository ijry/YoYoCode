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
import { spawnSync } from "node:child_process"
import { adaptFigCraftUi } from "./adapt-figcraft-ui.mjs"

const PACKAGE_DIR = resolve(dirname(fileURLToPath(import.meta.url)), "..")
const defaultFigCraftRoots = [
  resolve(PACKAGE_DIR, "../../../../otools/otools-figcraft"),
  resolve(PACKAGE_DIR, "../../otools/otools-figcraft"),
  resolve(PACKAGE_DIR, "../otools-figcraft"),
]
const defaultFigCraftRoot =
  defaultFigCraftRoots.find((root) => existsSync(join(root, "plugin.json"))) ??
  defaultFigCraftRoots[0]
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
  const figcraftRoot =
    options.figcraftRoot ?? process.env.FIGCRAFT_ROOT ?? defaultFigCraftRoot
  const root = resolve(figcraftRoot)
  if (
    !existsSync(join(root, "plugin.json")) ||
    !existsSync(join(root, "dist"))
  ) {
    throw new Error(
      `FigCraft source not found at ${root}; set FIGCRAFT_ROOT to override the repository-relative source.`
    )
  }
  const manifest = readManifest(packageDir)
  const runtimeSource = join(packageDir, "src", "index.ts")
  requireFile(runtimeSource, "runtime entry source missing: src/index.ts")
  const outDir = join(packageDir, "dist")
  rmSync(outDir, { recursive: true, force: true })
  mkdirSync(outDir, { recursive: true })
  for (const file of ["codeg-extension.json", "README.md"]) {
    requireFile(join(packageDir, file), `package file missing: ${file}`)
    cpSync(join(packageDir, file), join(outDir, file))
  }
  const skillsSource = join(packageDir, "skills")
  requireFile(skillsSource, "Skill resources missing: skills")
  cpSync(skillsSource, join(outDir, "skills"), { recursive: true })
  buildRuntime(packageDir, outDir, runtimeSource)
  const figcraftTarget = join(outDir, "ui", "figcraft")
  mkdirSync(figcraftTarget, { recursive: true })
  cpSync(join(root, "dist"), figcraftTarget, { recursive: true })
  const esbuild = require("esbuild")
  const frameBundle = esbuild.buildSync({
    entryPoints: [join(packageDir, "src", "frame-bootstrap.ts")],
    bundle: true,
    platform: "browser",
    format: "iife",
    target: "es2020",
    write: false,
    logLevel: "silent",
  }).outputFiles[0].text
  adaptFigCraftUi({
    sourceDir: figcraftTarget,
    destinationDir: figcraftTarget,
    bridgeScript: frameBundle,
  })
  const files = []
  const walk = (dir, prefix = "") => {
    for (const entry of require("node:fs").readdirSync(dir, {
      withFileTypes: true,
    })) {
      const relative = prefix ? `${prefix}/${entry.name}` : entry.name
      if (entry.isDirectory()) walk(join(dir, entry.name), relative)
      else if (entry.name !== "package.json") files.push(relative)
    }
  }
  walk(outDir)
  writeFileSync(
    join(outDir, "package.json"),
    `${JSON.stringify({ name: "@yoyocode/figcraft-extension", version: manifest.version, files: files.sort() }, null, 2)}\n`
  )
  return { outDir }
}

if (
  process.argv[1] &&
  resolve(process.argv[1]) === resolve(fileURLToPath(import.meta.url))
) {
  const root = process.env.FIGCRAFT_ROOT ?? defaultFigCraftRoot
  if (process.argv.includes("--build-figcraft")) {
    const script = join(resolve(root), "scripts", "build-wasm.mjs")
    const buildEnv = { ...process.env }
    delete buildEnv.NO_COLOR
    const buildResult = spawnSync(process.execPath, [script], {
      cwd: resolve(root),
      stdio: "inherit",
      env: buildEnv,
    })
    if (buildResult.error) throw buildResult.error
    if (buildResult.status !== 0)
      throw new Error(
        `FigCraft WebAssembly build failed with status ${buildResult.status ?? "unknown"}`
      )
  }
  buildPackage({ packageDir: PACKAGE_DIR, figcraftRoot: root })
}

export { buildPackage, defaultFigCraftRoot }
