import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { describe, expect, it } from "vitest"

const root = new URL("..", import.meta.url)
const script = new URL("../scripts/sync-tools.mjs", import.meta.url)
const fixture = new URL("./fixtures/tool-definitions.json", import.meta.url)

async function loadSync() {
  return (await import(/* @vite-ignore */ script.href)) as {
    generateFromDefinitions: (input: {
      plugin: { mcp: { expose: string[]; annotations?: Record<string, unknown> } }
      definitions: unknown[]
      sourceRevision?: string
    }) => unknown
    writeGenerated: (options: {
      packageDir: string
      plugin: { mcp: { expose: string[]; annotations?: Record<string, unknown> } }
      definitions: unknown[]
      sourceRevision?: string
    }) => void
  }
}

function input() {
  return JSON.parse(readFileSync(fixture, "utf8")) as {
    allowlist: string[]
    annotations: Record<string, unknown>
    definitions: unknown[]
  }
}

describe("FigCraft tool catalogue sync", () => {
  it("keeps allowlist order, filters upstream tools, and annotates descriptions", async () => {
    const sync = await loadSync()
    const data = input()
    const generated = sync.generateFromDefinitions({
      plugin: { mcp: { expose: data.allowlist, annotations: data.annotations } },
      definitions: data.definitions,
      sourceRevision: "fixture-rev",
    }) as { sourceRevision: string; tools: Array<{ name: string; description: string }> }

    expect(generated.sourceRevision).toBe("fixture-rev")
    expect(generated.tools.map((tool) => tool.name)).toEqual(data.allowlist)
    expect(generated.tools.map((tool) => tool.description)).toEqual([
      "Lists commands. [Read-only]",
      "Creates a node. [Destructive]",
      "Inspects the document. [Read-only]",
      "Exports inline content.",
    ])
  })

  it("refuses an allowlist name absent from the definitions", async () => {
    const sync = await loadSync()
    const data = input()
    expect(() =>
      sync.generateFromDefinitions({
        plugin: { mcp: { expose: [...data.allowlist, "missing_tool"] } },
        definitions: data.definitions,
      })
    ).toThrow("allowlisted FigCraft tool is missing: missing_tool")
  })

  it("refuses a non-object input schema", async () => {
    const sync = await loadSync()
    const data = input()
    expect(() =>
      sync.generateFromDefinitions({
        plugin: { mcp: { expose: ["bad"] } },
        definitions: [
          { name: "bad", description: "bad", inputSchema: { type: "string" } },
        ],
      })
    ).toThrow("inputSchema must be an object schema: bad")
  })

  it("writes byte-identical generated output on repeated runs", async () => {
    const sync = await loadSync()
    const data = input()
    const packageDir = mkdtempSync(join(tmpdir(), "figcraft-tool-sync-"))
    try {
      writeFileSync(join(packageDir, "codeg-extension.json"), JSON.stringify({ format: 1, contributes: { tools: [] } }))
      const options = {
        packageDir,
        plugin: { mcp: { expose: data.allowlist, annotations: data.annotations } },
        definitions: data.definitions,
        sourceRevision: "fixture-rev",
      }
      sync.writeGenerated(options)
      const firstTools = readFileSync(join(packageDir, "src", "generated-tools.json"), "utf8")
      const firstManifest = readFileSync(join(packageDir, "codeg-extension.json"), "utf8")
      sync.writeGenerated(options)
      expect(readFileSync(join(packageDir, "src", "generated-tools.json"), "utf8")).toBe(firstTools)
      expect(readFileSync(join(packageDir, "codeg-extension.json"), "utf8")).toBe(firstManifest)
    } finally {
      rmSync(packageDir, { recursive: true, force: true })
    }
  })
})


