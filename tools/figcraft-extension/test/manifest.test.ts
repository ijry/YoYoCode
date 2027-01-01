import { readFileSync } from "node:fs"
import { resolve } from "node:path"
import { describe, expect, it } from "vitest"

const root = resolve(import.meta.dirname, "..")

type Manifest = {
  format?: number
  id?: string
  version?: string
  api?: number
  runtime?: { node?: string; main?: string }
  contributes?: {
    panels?: Array<{
      id?: string
      placements?: string[]
      ui?: string
      entry?: string
      nav?: unknown
    }>
    mcp?: unknown[]
  }
}

function readManifest(): Manifest {
  return JSON.parse(
    readFileSync(resolve(root, "codeg-extension.json"), "utf8")
  ) as Manifest
}

describe("FigCraft extension manifest", () => {
  it("declares the fixed package identity and runtime", () => {
    expect(readManifest()).toMatchObject({
      format: 1,
      id: "yoyocode.figcraft",
      version: "0.1.0",
      api: 1,
      runtime: { node: ">=20", main: "dist/index.js" },
    })
  })

  it("declares one FigCraft frame for workspace and page", () => {
    expect(readManifest().contributes?.panels).toEqual([
      expect.objectContaining({
        id: "figcraft",
        placements: ["workspace", "page"],
        ui: "frame",
        entry: "ui/figcraft/index.html",
        nav: expect.any(Object),
      }),
    ])
  })

  it("does not declare an independent MCP server", () => {
    expect(readManifest().contributes?.mcp ?? []).toEqual([])
  })
})
