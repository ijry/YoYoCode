import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs"
import { dirname, join, resolve } from "node:path"
import { fileURLToPath } from "node:url"

const PACKAGE_DIR = resolve(dirname(fileURLToPath(import.meta.url)), "..")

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

function generateFromDefinitions({ plugin, definitions, sourceRevision = "unknown" }) {
  const expose = plugin?.mcp?.expose
  if (!Array.isArray(expose) || expose.length === 0) {
    throw new Error("plugin.json mcp.expose must be a non-empty array")
  }
  const byName = new Map(
    definitions.map((definition) => [definition?.name, definition])
  )
  const tools = expose.map((name) => {
    const definition = byName.get(name)
    if (!definition) {
      throw new Error(`allowlisted FigCraft tool is missing: ${name}`)
    }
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

function manifestTools(generated) {
  return generated.tools.map((tool) => ({
    id: tool.name,
    description: { en: tool.description, "zh-CN": tool.description },
    input: tool.inputSchema,
  }))
}

function writeGenerated({ packageDir, plugin, definitions, sourceRevision }) {
  const generated = generateFromDefinitions({ plugin, definitions, sourceRevision })
  const sourceDir = join(packageDir, "src")
  mkdirSync(sourceDir, { recursive: true })
  writeFileSync(
    join(sourceDir, "generated-tools.json"),
    `${JSON.stringify(generated, null, 2)}\n`
  )
  const manifestPath = join(packageDir, "codeg-extension.json")
  const manifest = JSON.parse(readFileSync(manifestPath, "utf8"))
  manifest.contributes = { ...(manifest.contributes ?? {}), tools: manifestTools(generated) }
  writeFileSync(manifestPath, `${JSON.stringify(manifest, null, 2)}\n`)
  return generated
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

async function main(argv = process.argv.slice(2)) {
  const args = parseArgs(argv)
  const source = args.get("from-definitions")
  const figcraftRoot = args.get("figcraft-root") ?? process.env.FIGCRAFT_ROOT
  if (!source && !figcraftRoot) throw new Error("--figcraft-root or --from-definitions is required")
  const definitions = source
    ? JSON.parse(readFileSync(resolve(source), "utf8")).definitions
    : (() => {\n        const definitionsFile = join(resolve(figcraftRoot), "upstream", "crates", "mcp", "tool-definitions.json")\n        if (existsSync(definitionsFile)) return JSON.parse(readFileSync(definitionsFile, "utf8"))\n        throw new Error(`FigCraft definitions dump missing: ${definitionsFile}; use --from-definitions for fixture mode`)\n      })()
  const plugin = JSON.parse(readFileSync(join(resolve(figcraftRoot ?? PACKAGE_DIR), "plugin.json"), "utf8"))
  const sourceRevision = figcraftRoot
    ? readFileSync(join(resolve(figcraftRoot), "upstream.pin"), "utf8").trim()
    : "fixture"
  const generated = generateFromDefinitions({ plugin, definitions, sourceRevision })
  if (args.get("check")) {
    const current = JSON.parse(readFileSync(join(PACKAGE_DIR, "src", "generated-tools.json"), "utf8"))
    if (JSON.stringify(current) !== JSON.stringify(generated)) throw new Error("generated FigCraft tool catalogue is stale")
    return
  }
  if (!args.get("write")) throw new Error("--write is required")
  writeGenerated({ packageDir: PACKAGE_DIR, plugin, definitions, sourceRevision })
}

if (process.argv[1] && resolve(process.argv[1]) === resolve(fileURLToPath(import.meta.url))) {
  await main()
}

export { generateFromDefinitions, main, writeGenerated }

