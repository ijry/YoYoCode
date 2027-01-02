import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs"
import { join } from "node:path"
import { afterEach, describe, expect, it } from "vitest"

import { verifyPackage } from "../scripts/verify-package.mjs"

const roots: string[] = []
function fixture() {
  const root = mkdtempSync(join(process.env.TEMP ?? ".", "figcraft-package-"))
  roots.push(root)
  const dist = join(root, "dist")
  mkdirSync(join(dist, "dist"), { recursive: true })
  mkdirSync(join(dist, "ui", "figcraft"), { recursive: true })
  const tools = Array.from({ length: 18 }, (_, index) => ({
    id: `tool-${index}`,
    description: { en: `Tool ${index}` },
    input: { type: "object", properties: {} },
  }))
  writeFileSync(
    join(dist, "codeg-extension.json"),
    JSON.stringify(
      {
        format: 1,
        id: "yoyocode.figcraft",
        version: "0.1.0",
        api: 1,
        runtime: { node: ">=20", main: "dist/index.js" },
        contributes: {
          tools,
          panels: [
            {
              id: "figcraft",
              placements: ["workspace", "page"],
              ui: "frame",
              entry: "ui/figcraft/index.html",
              nav: {},
            },
          ],
        },
      },
      null,
      2
    )
  )
  writeFileSync(join(dist, "dist", "index.js"), "console.log('runtime')")
  writeFileSync(join(dist, "ui", "figcraft", "index.html"), "<html></html>")
  writeFileSync(join(dist, "ui", "figcraft", "figcraft_bg.wasm"), "wasm")
  mkdirSync(join(dist, "skills"), { recursive: true })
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
    writeFileSync(join(dist, "skills", skill), `# ${skill}`)
  return { root, dist }
}

afterEach(() => {
  for (const root of roots.splice(0))
    rmSync(root, { recursive: true, force: true })
})

describe("FigCraft package verification", () => {
  it("accepts a complete clean package", () => {
    const { dist } = fixture()
    const report = verifyPackage(dist)
    expect(report.toolCount).toBe(18)
    expect(report.frameEntry).toBe("ui/figcraft/index.html")
    expect(report.wasmFiles).toEqual(["ui/figcraft/figcraft_bg.wasm"])
    expect(report.skillFiles).toHaveLength(8)
    expect(report.absolutePathLeaks).toEqual([])
  })

  it("rejects a package without a wasm asset", () => {
    const { dist } = fixture()
    rmSync(join(dist, "ui", "figcraft", "figcraft_bg.wasm"))
    expect(() => verifyPackage(dist)).toThrow(/wasm/i)
  })

  it("rejects forbidden host strings and absolute path leaks", () => {
    const { dist } = fixture()
    writeFileSync(join(dist, "README.md"), "C:/secret/FIGCRAFT_ROOT")
    writeFileSync(
      join(dist, "ui", "figcraft", "index.html"),
      "__TAURI_INTERNALS__ ardot.tencent.com X-WorkBuddy-Session-Id"
    )
    expect(() => verifyPackage(dist)).toThrow(/forbidden|absolute/i)
  })

  it("rejects duplicate tool ids", () => {
    const { dist } = fixture()
    const manifest = JSON.parse(
      readFileSync(join(dist, "codeg-extension.json"), "utf8")
    )
    manifest.contributes.tools[1].id = manifest.contributes.tools[0].id
    writeFileSync(join(dist, "codeg-extension.json"), JSON.stringify(manifest))
    expect(() => verifyPackage(dist)).toThrow(/unique|duplicate/i)
  })

  it("rejects invalid manifest paths and tool counts", () => {
    const { dist } = fixture()
    const manifest = JSON.parse(
      readFileSync(join(dist, "codeg-extension.json"), "utf8")
    )
    manifest.contributes.tools.pop()
    manifest.contributes.panels[0].entry = "../outside.html"
    writeFileSync(join(dist, "codeg-extension.json"), JSON.stringify(manifest))
    expect(() => verifyPackage(dist)).toThrow(/18|path|invalid/i)
  })
})
