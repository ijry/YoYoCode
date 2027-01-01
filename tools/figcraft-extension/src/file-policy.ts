import { FigCraftError } from "./errors"

function record(value: unknown): Record<string, unknown> | undefined {
  if (!value || typeof value !== "object" || Array.isArray(value)) return undefined
  return value as Record<string, unknown>
}

function hasFilesystemPath(input: unknown): boolean {
  const value = record(input)?.path
  if (value === undefined || value === null) return false
  if (typeof value !== "string") return true
  return value.trim().length > 0
}

export function assertFilePolicy(tool: string, input: unknown): void {
  if (tool === "open_file" || tool === "save_file") {
    throw new FigCraftError(
      "figcraft_unsupported_file_io",
      `${tool} is unavailable in the FigCraft extension MVP; use inline canvas operations instead.`
    )
  }
  if ((tool === "export" || tool === "screenshot") && hasFilesystemPath(input)) {
    throw new FigCraftError(
      "figcraft_unsupported_file_io",
      `${tool} with a filesystem path is unavailable in the FigCraft extension MVP; remove path to receive inline content.`
    )
  }
}
