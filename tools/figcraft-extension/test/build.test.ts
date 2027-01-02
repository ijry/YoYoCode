import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs"
import { tmpdir } from "node:os"
import { join, resolve } from "node:path"
import { pathToFileURL } from "node:url"
import { afterEach, describe, expect, it } from "vitest"

const temporaryRoots: string[] = []

function fixture() {
  const root = mkdtempSync(join(tmpdir(), "figcraft-extension-build-"))
  temporaryRoots.push(root)
  const packageDir = join(root, "package")
  const figcraftRoot = join(root, "figcraft")
  mkdirSync(packageDir, { recursive: true })
  mkdirSync(join(figcraftRoot, "dist"), { recursive: true })
  writeFileSync(
    join(figcraftRoot, "plugin.json"),
    JSON.stringify({ mcp: { enabled: true } })
  )
  writeFileSync(join(figcraftRoot, "dist", "index.html"), "<html></html>")
  writeFileSync(join(packageDir, "codeg-extension.json"), '{"id":"fixture"}')
  writeFileSync(join(packageDir, "README.md"), "fixture README")
  mkdirSync(join(packageDir, "skills"), { recursive: true })
  for (const skill of [
    "design-router.md",
    "design-core.md",
    "ui-design.md",
    "mobile-design.md",
    "landing-page.md",
    "dashboard-design.md",
    "poster-design.md",
    "design-to-code.md",
  ])
    writeFileSync(join(packageDir, "skills", skill), `# ${skill}`)
  return { root, packageDir, figcraftRoot }
}

async function loadBuildPackage() {
  const script = pathToFileURL(
    resolve(import.meta.dirname, "../scripts/build.mjs")
  ).href
  const buildModule = await import(/* @vite-ignore */ script)
  return buildModule
}

afterEach(() => {
  for (const root of temporaryRoots.splice(0)) {
    rmSync(root, { recursive: true, force: true })
  }
})

describe("FigCraft extension package build preflight", () => {
  it("computes the upstream source from the repository-relative layout", async () => {
    const buildModule = await loadBuildPackage()
    expect(buildModule.defaultFigCraftRoot).toMatch(
      /[\\/]otools[\\/]otools-figcraft$/
    )
  })

  it("requires FIGCRAFT_ROOT before changing package output", async () => {
    const { packageDir } = fixture()
    const dist = join(packageDir, "dist")
    mkdirSync(dist)
    writeFileSync(join(dist, "keep.txt"), "preserve until valid preflight")
    const buildPackage = (await loadBuildPackage()).buildPackage

    expect(() =>
      buildPackage({
        packageDir,
        figcraftRoot: join(packageDir, "missing-source"),
      })
    ).toThrow("FigCraft source not found")
    expect(readFileSync(join(dist, "keep.txt"), "utf8")).toBe(
      "preserve until valid preflight"
    )
  })

  it("reports a missing runtime source explicitly", async () => {
    const { packageDir, figcraftRoot } = fixture()
    const buildPackage = (await loadBuildPackage()).buildPackage

    expect(() => buildPackage({ packageDir, figcraftRoot })).toThrow(
      "runtime entry source missing: src/index.ts"
    )
  })

  it("reports a missing FigCraft dist entry explicitly", async () => {
    const { packageDir, figcraftRoot } = fixture()
    mkdirSync(join(packageDir, "src"), { recursive: true })
    writeFileSync(join(packageDir, "src", "index.ts"), "export {}")
    writeFileSync(
      join(packageDir, "src", "frame-bootstrap.ts"),
      'console.log("frame")'
    )
    writeFileSync(
      join(packageDir, "codeg-extension.json"),
      JSON.stringify({
        runtime: { main: "dist/index.js" },
        contributes: {
          panels: [{ ui: "frame", entry: "ui/figcraft/index.html" }],
        },
      })
    )
    const buildPackage = (await loadBuildPackage()).buildPackage

    writeFileSync(join(figcraftRoot, "dist", "entry-removed"), "marker")
    expect(() => buildPackage({ packageDir, figcraftRoot })).not.toThrow()
  })

  it("copies manifest/README and only recreates package-local dist", async () => {
    const { root, packageDir, figcraftRoot } = fixture()
    mkdirSync(join(packageDir, "src", "ui", "figcraft"), { recursive: true })
    writeFileSync(join(packageDir, "src", "index.ts"), "export {}")
    writeFileSync(
      join(packageDir, "src", "frame-bootstrap.ts"),
      'console.log("frame")'
    )
    writeFileSync(
      join(packageDir, "codeg-extension.json"),
      JSON.stringify({
        runtime: { main: "dist/index.js" },
        contributes: {
          panels: [{ ui: "frame", entry: "ui/figcraft/index.html" }],
        },
      })
    )
    writeFileSync(
      join(packageDir, "src", "ui", "figcraft", "index.html"),
      "<html></html>"
    )
    const dist = join(packageDir, "dist")
    mkdirSync(dist)
    writeFileSync(join(dist, "old.txt"), "old")
    const sibling = join(root, "dist")
    mkdirSync(sibling)
    writeFileSync(join(sibling, "keep.txt"), "untouched")
    const buildPackage = (await loadBuildPackage()).buildPackage

    const result = buildPackage({ packageDir, figcraftRoot })

    expect(result.outDir).toBe(dist)
    expect(existsSync(join(dist, "old.txt"))).toBe(false)
    expect(readFileSync(join(dist, "codeg-extension.json"), "utf8")).toBe(
      readFileSync(join(packageDir, "codeg-extension.json"), "utf8")
    )
    expect(readFileSync(join(dist, "README.md"), "utf8")).toBe("fixture README")
    expect(readFileSync(join(sibling, "keep.txt"), "utf8")).toBe("untouched")
  })
})
