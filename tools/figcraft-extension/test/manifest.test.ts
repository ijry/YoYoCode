import { readFileSync } from "node:fs"
import { resolve } from "node:path"
import { describe, expect, it } from "vitest"

const root = resolve(import.meta.dirname, "..")

function readJson<T>(path: string): T {
  return JSON.parse(readFileSync(resolve(root, path), "utf8")) as T
}

type Manifest = {
  format?: number
  id?: string
  version?: string
  codeg?: string
  api?: number
  runtime?: { node?: string; main?: string }
  contributes?: {
    tools?: Array<{ id?: string; input?: { type?: string } }>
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

describe("FigCraft extension manifest", () => {
  const manifest = readJson<Manifest>("codeg-extension.json")

  it("declares the fixed package identity and runtime", () => {
    expect(manifest).toMatchObject({
      format: 1,
      id: "yoyocode.figcraft",
      version: "0.1.0",
      codeg: ">=0.60.0",
      api: 1,
      runtime: { node: ">=20", main: "dist/index.js" },
    })
  })

  it("declares one FigCraft frame for workspace and page", () => {
    expect(manifest.contributes?.panels).toEqual([
      expect.objectContaining({
        id: "figcraft",
        placements: ["workspace", "page"],
        ui: "frame",
        entry: "ui/figcraft/index.html",
        nav: expect.any(Object),
      }),
    ])
  })

  it("declares the 18 unique OTools allowlisted object-schema tools", () => {
    const tools = manifest.contributes?.tools ?? []
    expect(tools).toHaveLength(18)
    expect(new Set(tools.map((tool) => tool.id)).size).toBe(18)
    expect(tools.every((tool) => tool.input?.type === "object")).toBe(true)
  })

  it("does not declare an independent MCP server", () => {
    expect(manifest.contributes?.mcp ?? []).toEqual([])
  })
})

