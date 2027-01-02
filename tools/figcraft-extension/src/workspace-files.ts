import { mkdir, readFile, rename, rm, writeFile } from "node:fs/promises"
import { randomUUID } from "node:crypto"
import {
  basename,
  extname,
  isAbsolute,
  join,
  relative,
  resolve,
} from "node:path"

export const FIGCRAFT_WORKSPACE_DIR = ".yoyocode/figcraft"
export const MAX_WORKSPACE_FILE_BYTES = 64 * 1024 * 1024

function safeName(name: string): string {
  const base = basename(name.trim() || "design")
  const withoutExtension = base.replace(/\.(figcraft|fig)$/i, "")
  const clean = withoutExtension
    .replace(/[<>:"/\\|?*\x00-\x1f]/g, "-")
    .replace(/\s+/g, "-")
    .replace(/-+/g, "-")
    .replace(/^[-.]+|[-.]+$/g, "")
  return `${clean || "design"}.figcraft`
}

function assertInsideWorkspace(workspace: string, candidate: string): string {
  const root = resolve(workspace)
  const path = resolve(candidate)
  const rest = relative(root, path)
  if (
    rest === ".." ||
    rest.startsWith(`..${process.platform === "win32" ? "\\" : "/"}`) ||
    isAbsolute(rest)
  ) {
    throw new Error(`path is outside workspace: ${candidate}`)
  }
  return path
}

export function workspaceDefaultPath(workspace: string, name: string): string {
  return join(resolve(workspace), FIGCRAFT_WORKSPACE_DIR, safeName(name))
}

export function resolveWorkspacePath(
  workspace: string,
  requestedPath: string | undefined,
  fallbackName: string
): string {
  const raw = requestedPath?.trim()
  const candidate = raw
    ? isAbsolute(raw)
      ? raw
      : join(workspace, raw)
    : workspaceDefaultPath(workspace, fallbackName)
  const path = assertInsideWorkspace(workspace, candidate)
  if (raw && !extname(path)) return `${path}.figcraft`
  return path
}

function decode(dataBase64: string): Buffer {
  if (typeof dataBase64 !== "string" || !dataBase64.trim()) {
    throw new Error("dataBase64 is required")
  }
  const bytes = Buffer.from(dataBase64, "base64")
  if (bytes.length > MAX_WORKSPACE_FILE_BYTES) {
    throw new Error(`file exceeds ${MAX_WORKSPACE_FILE_BYTES} bytes`)
  }
  return bytes
}

export async function readWorkspaceFile(
  workspace: string,
  requestedPath: string
) {
  const path = resolveWorkspacePath(workspace, requestedPath, "design")
  let bytes: Buffer
  try {
    bytes = await readFile(path)
  } catch (error) {
    const code =
      error && typeof error === "object" && "code" in error
        ? error.code
        : undefined
    if (code === "ENOENT")
      throw new Error(`workspace file does not exist: ${path}`)
    throw error
  }
  if (bytes.length > MAX_WORKSPACE_FILE_BYTES) {
    throw new Error(`file exceeds ${MAX_WORKSPACE_FILE_BYTES} bytes`)
  }
  return { path, name: basename(path), dataBase64: bytes.toString("base64") }
}

export async function writeWorkspaceFile(
  workspace: string,
  requestedPath: string | undefined,
  dataBase64: string,
  fallbackName: string
) {
  const path = resolveWorkspacePath(workspace, requestedPath, fallbackName)
  const bytes = decode(dataBase64)
  await mkdir(resolve(path, ".."), { recursive: true })
  const temporary = `${path}.${randomUUID()}.tmp`
  try {
    await writeFile(temporary, bytes, { flag: "wx" })
    await rename(temporary, path)
  } finally {
    await rm(temporary, { force: true }).catch(() => {})
  }
  return { path, bytes: bytes.length }
}
