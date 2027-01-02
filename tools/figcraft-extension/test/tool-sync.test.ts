import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { fileURLToPath } from "node:url"
import { describe, expect, it } from "vitest"

const script = new URL("../scripts/sync-tools.mjs", import.meta.url)
const fixture = new URL("./fixtures/tool-definitions.json", import.meta.url)

async function loadSync() {
  return (await import(/* @vite-ignore */ script.href)) as {
    cargoManifest: (cratePath: string) => string
    generateFromDefinitions: (input: {
      plugin: {
        mcp: { expose: string[]; annotations?: Record<string, unknown> }
      }
      definitions: unknown[]
      sourceRevision?: string
    }) => unknown
    main: (argv: string[], options?: { packageDir?: string }) => Promise<void>
    writeGenerated: (options: {
      packageDir: string
      plugin: {
        mcp: { expose: string[]; annotations?: Record<string, unknown> }
      }
      definitions: unknown[]
      sourceRevision?: string
    }) => void
    sourceRevisionFromPin: (text: string) => string
    buildDefinitionProgram: (tools: string, inspect: string) => string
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
      plugin: {
        mcp: { expose: data.allowlist, annotations: data.annotations },
      },
      definitions: data.definitions,
      sourceRevision: "fixture-rev",
    }) as {
      sourceRevision: string
      tools: Array<{ name: string; description: string }>
    }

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
      writeFileSync(
        join(packageDir, "codeg-extension.json"),
        JSON.stringify({ format: 1, contributes: { tools: [] } })
      )
      const options = {
        packageDir,
        plugin: {
          mcp: { expose: data.allowlist, annotations: data.annotations },
        },
        definitions: data.definitions,
        sourceRevision: "fixture-rev",
      }
      sync.writeGenerated(options)
      const firstTools = readFileSync(
        join(packageDir, "src", "generated-tools.json"),
        "utf8"
      )
      const firstManifest = readFileSync(
        join(packageDir, "codeg-extension.json"),
        "utf8"
      )
      sync.writeGenerated(options)
      expect(
        readFileSync(join(packageDir, "src", "generated-tools.json"), "utf8")
      ).toBe(firstTools)
      expect(
        readFileSync(join(packageDir, "codeg-extension.json"), "utf8")
      ).toBe(firstManifest)
    } finally {
      rmSync(packageDir, { recursive: true, force: true })
    }
  })

  it("extracts the pinned upstream commit from upstream.pin JSON", async () => {
    const sync = await loadSync()
    expect(
      sync.sourceRevisionFromPin(JSON.stringify({ commit: "abc123" }))
    ).toBe("abc123")
    expect(() =>
      sync.sourceRevisionFromPin(JSON.stringify({ ref: "main" }))
    ).toThrow("upstream.pin is missing commit")
  })
  it("uses the isolated Rust helper resolver without a path dependency", async () => {
    const sync = await loadSync()
    const manifest = sync.cargoManifest("D:\\Repos\\otools\\crates\\mcp")
    expect(manifest).toContain('resolver = "3"')
    expect(manifest).toContain('name = "figcraft-tool-definitions"')
    expect(manifest).not.toContain("figcraft-mcp")
  })

  it("builds a definitions-only program from the upstream source slices", async () => {
    const sync = await loadSync()
    const program = sync.buildDefinitionProgram(
      `fn num(desc: &str) -> Value { json!({"type":"number", "description":desc}) }\npub const TOOL_NAMES: &[&str] = &["test"];\npub fn tool_definitions() -> Vec<Value> { tools() }\nfn tools() -> Vec<Value> { vec![tool("test", "Test", "test", obj(json!({}), &[]), true)] }\n// ---------- helpers ----------`,
      `pub const NODE_KEYS: &[&str] = &[\n"id",\n"name",\n];\n`
    )
    expect(program).toContain(
      'pub const NODE_KEYS: &[&str] = &[\n"id",\n"name",\n];'
    )
    expect(program).toContain("pub fn tool_definitions()")
    expect(program).not.toContain("figcraft_engine::")
  })

  it("accepts CRLF manifest files during generated drift checks", async () => {
    const sync = await loadSync()
    const data = input()
    const packageDir = mkdtempSync(join(tmpdir(), "figcraft-tool-crlf-"))
    try {
      writeFileSync(
        join(packageDir, "codeg-extension.json"),
        JSON.stringify({ format: 1, contributes: { tools: [] } })
      )
      await sync.main(
        ["--from-definitions", fileURLToPath(fixture), "--write"],
        { packageDir }
      )
      const manifestPath = join(packageDir, "codeg-extension.json")
      writeFileSync(
        manifestPath,
        readFileSync(manifestPath, "utf8").replaceAll("\n", "\r\n")
      )
      await expect(
        sync.main(["--from-definitions", fileURLToPath(fixture), "--check"], {
          packageDir,
        })
      ).resolves.toBeUndefined()
      expect(data.allowlist).toHaveLength(4)
    } finally {
      rmSync(packageDir, { recursive: true, force: true })
    }
  })

  it("runs the fixture CLI against its embedded plugin allowlist", async () => {
    const sync = await loadSync()
    const data = input()
    const packageDir = mkdtempSync(join(tmpdir(), "figcraft-tool-cli-"))
    try {
      writeFileSync(
        join(packageDir, "codeg-extension.json"),
        JSON.stringify({ format: 1, contributes: { tools: [] } })
      )
      await sync.main(
        ["--from-definitions", fileURLToPath(fixture), "--write"],
        { packageDir }
      )
      const manifest = JSON.parse(
        readFileSync(join(packageDir, "codeg-extension.json"), "utf8")
      )
      expect(
        manifest.contributes.tools.map((tool: { id: string }) => tool.id)
      ).toEqual(data.allowlist)
    } finally {
      rmSync(packageDir, { recursive: true, force: true })
    }
  })
})
