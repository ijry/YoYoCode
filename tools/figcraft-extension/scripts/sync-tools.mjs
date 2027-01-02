import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs"
import { dirname, join, resolve } from "node:path"
import { tmpdir } from "node:os"
import { spawnSync } from "node:child_process"
import { fileURLToPath } from "node:url"

const PACKAGE_DIR = resolve(dirname(fileURLToPath(import.meta.url)), "..")
const defaultFigCraftRoots = [
  resolve(PACKAGE_DIR, "../../../../otools/otools-figcraft"),
  resolve(PACKAGE_DIR, "../../otools/otools-figcraft"),
  resolve(PACKAGE_DIR, "../otools-figcraft"),
]
const defaultFigCraftRoot =
  defaultFigCraftRoots.find((root) => existsSync(join(root, "plugin.json"))) ??
  defaultFigCraftRoots[0]

function objectSchema(value, name) {
  if (!value || value.type !== "object") {
    throw new Error(`inputSchema must be an object schema: ${name}`)
  }
  return value
}

function annotationSuffix(annotation) {
  if (annotation?.destructive) return " [Destructive]"
  if (annotation?.readOnly) return " [Read-only]"
  return ""
}

function generateFromDefinitions({
  plugin,
  definitions,
  sourceRevision = "unknown",
}) {
  const expose = plugin?.mcp?.expose
  if (!Array.isArray(expose) || expose.length === 0) {
    throw new Error("plugin.json mcp.expose must be a non-empty array")
  }
  if (new Set(expose).size !== expose.length) {
    throw new Error("plugin.json mcp.expose contains duplicate names")
  }
  const byName = new Map(
    definitions.map((definition) => [definition?.name, definition])
  )
  const tools = expose.map((name) => {
    const definition = byName.get(name)
    if (!definition)
      throw new Error(`allowlisted FigCraft tool is missing: ${name}`)
    const annotation = plugin.mcp.annotations?.[name]
    return {
      name,
      description: `${definition.description ?? name}${annotationSuffix(annotation)}`,
      inputSchema: objectSchema(definition.inputSchema, name),
      ...(annotation ? { annotations: annotation } : {}),
    }
  })
  return { sourceRevision, tools }
}

function sourceRevisionFromPin(text) {
  const value = JSON.parse(text)
  if (typeof value.commit !== "string" || !value.commit.trim()) {
    throw new Error("upstream.pin is missing commit")
  }
  return value.commit.trim()
}
function manifestTools(generated) {
  return generated.tools.map((tool) => ({
    id: tool.name,
    description: { en: tool.description, "zh-CN": tool.description },
    input: tool.inputSchema,
  }))
}

function generatedText(generated) {
  return `${JSON.stringify(generated, null, 2)}\n`
}

function manifestText(packageDir, generated) {
  const manifest = JSON.parse(
    readFileSync(join(packageDir, "codeg-extension.json"), "utf8")
  )
  manifest.contributes = {
    ...(manifest.contributes ?? {}),
    tools: manifestTools(generated),
  }
  return `${JSON.stringify(manifest, null, 2)}\n`
}

function writeGenerated({ packageDir, plugin, definitions, sourceRevision }) {
  const generated = generateFromDefinitions({
    plugin,
    definitions,
    sourceRevision,
  })
  const sourceDir = join(packageDir, "src")
  mkdirSync(sourceDir, { recursive: true })
  writeFileSync(
    join(sourceDir, "generated-tools.json"),
    generatedText(generated)
  )
  writeFileSync(
    join(packageDir, "codeg-extension.json"),
    manifestText(packageDir, generated)
  )
  return generated
}

function cargoManifest() {
  return `[package]\nname = "figcraft-tool-definitions"\nresolver = "3"\nversion = "0.0.0"\nedition = "2024"\n\n[dependencies]\nserde_json = "1"\n`
}

function sourceSlice(source, startMarker, endMarker, label) {
  const start = source.indexOf(startMarker)
  const end = source.indexOf(endMarker, start + startMarker.length)
  if (start < 0 || end < 0)
    throw new Error(`FigCraft source markers missing: ${label}`)
  return source.slice(start, end)
}

function buildDefinitionProgram(toolSource, inspectSource) {
  const helpersAndTools = sourceSlice(
    toolSource,
    "fn num(desc: &str) -> Value {",
    "// ---------- helpers ----------",
    "tool definitions"
  )
  const nodeKeys =
    sourceSlice(
      inspectSource,
      "pub const NODE_KEYS: &[&str] = &[",
      "\n];",
      "NODE_KEYS"
    ) + "\n];"
  const wasmTools = helpersAndTools
    .replaceAll("figcraft_engine::inspect::NODE_KEYS", "NODE_KEYS")
    .replace(
      /\n\s*#\[cfg\(not\(target_arch = "wasm32"\)\)\]\s*tool\(craft_control::agents::FOLDERS_TOOL,[^\n]*\n/,
      "\n"
    )
  if (
    wasmTools.includes("figcraft_engine::") ||
    wasmTools.includes("craft_control::")
  ) {
    throw new Error(
      "unexpected external reference in FigCraft tool definitions"
    )
  }
  return `use serde_json::{Value, json};\n${nodeKeys}\n${wasmTools}\nfn main() { println!("{}", serde_json::to_string(&tool_definitions()).unwrap()); }\n`
}

function dumpDefinitionsFromFigCraft(figcraftRoot) {
  const temp = mkdtempSync(join(tmpdir(), "figcraft-tool-definitions-"))
  try {
    const upstream = join(resolve(figcraftRoot), "upstream")
    const program = buildDefinitionProgram(
      readFileSync(join(upstream, "crates", "mcp", "src", "tools.rs"), "utf8"),
      readFileSync(
        join(upstream, "crates", "engine", "src", "automation", "inspect.rs"),
        "utf8"
      )
    )
    writeFileSync(join(temp, "Cargo.toml"), cargoManifest())
    mkdirSync(join(temp, "src"))
    writeFileSync(join(temp, "src", "main.rs"), program)
    const result = spawnSync(
      "cargo",
      [
        "run",
        "--quiet",
        "--offline",
        "--manifest-path",
        join(temp, "Cargo.toml"),
      ],
      {
        encoding: "utf8",
        timeout: 300_000,
        maxBuffer: 16 * 1024 * 1024,
        env: { ...process.env, CARGO_HOME: process.env.CARGO_HOME },
      }
    )
    if (result.status !== 0) {
      const details =
        result.error?.message ??
        result.signal ??
        result.stderr ??
        result.stdout ??
        "no cargo output"
      throw new Error(`FigCraft tool definition dump failed: ${details}`)
    }
    return JSON.parse(result.stdout.trim())
  } finally {
    rmSync(temp, { recursive: true, force: true })
  }
}

function parseArgs(argv) {
  const args = new Map()
  for (let i = 0; i < argv.length; i += 1) {
    const item = argv[i]
    if (!item.startsWith("--")) continue
    const key = item.slice(2)
    const next = argv[i + 1]
    if (next && !next.startsWith("--")) {
      args.set(key, next)
      i += 1
    } else {
      args.set(key, true)
    }
  }
  return args
}

async function main(argv = process.argv.slice(2), options = {}) {
  const args = parseArgs(argv)
  const source = args.get("from-definitions")
  const explicitRoot = args.get("figcraft-root") ?? process.env.FIGCRAFT_ROOT
  const figcraftRoot = explicitRoot ?? (source ? null : defaultFigCraftRoot)
  if (!source && !figcraftRoot)
    throw new Error("--figcraft-root or --from-definitions is required")
  if (!source && !existsSync(join(resolve(figcraftRoot), "plugin.json"))) {
    throw new Error(
      `FigCraft source not found at ${resolve(figcraftRoot)}; set FIGCRAFT_ROOT to override the repository-relative source.`
    )
  }
  const fixture = source
    ? JSON.parse(readFileSync(resolve(source), "utf8"))
    : null
  const definitions = fixture
    ? fixture.definitions
    : dumpDefinitionsFromFigCraft(figcraftRoot)
  const plugin = figcraftRoot
    ? JSON.parse(
        readFileSync(join(resolve(figcraftRoot), "plugin.json"), "utf8")
      )
    : {
        mcp: {
          expose: fixture.allowlist,
          annotations: fixture.annotations ?? {},
        },
      }
  const sourceRevision = figcraftRoot
    ? sourceRevisionFromPin(
        readFileSync(join(resolve(figcraftRoot), "upstream.pin"), "utf8")
      )
    : (fixture.sourceRevision ?? "fixture")
  const packageDir = resolve(options.packageDir ?? PACKAGE_DIR)
  const generated = generateFromDefinitions({
    plugin,
    definitions,
    sourceRevision,
  })
  if (args.get("check")) {
    const expectedGenerated = generatedText(generated)
    const expectedManifest = manifestText(packageDir, generated)
    const normalizeText = (text) => text.replaceAll("\r\n", "\n")
    if (
      normalizeText(
        readFileSync(join(packageDir, "src", "generated-tools.json"), "utf8")
      ) !== normalizeText(expectedGenerated)
    ) {
      throw new Error("generated FigCraft tool catalogue is stale")
    }
    if (
      normalizeText(
        readFileSync(join(packageDir, "codeg-extension.json"), "utf8")
      ) !== normalizeText(expectedManifest)
    ) {
      throw new Error("FigCraft manifest tool contributions are stale")
    }
    return
  }
  if (!args.get("write")) throw new Error("--write is required")
  writeGenerated({ packageDir, plugin, definitions, sourceRevision })
}

if (
  process.argv[1] &&
  resolve(process.argv[1]) === resolve(fileURLToPath(import.meta.url))
) {
  await main()
}

export {
  buildDefinitionProgram,
  cargoManifest,
  defaultFigCraftRoot,
  dumpDefinitionsFromFigCraft,
  generateFromDefinitions,
  main,
  sourceRevisionFromPin,
  writeGenerated,
}
