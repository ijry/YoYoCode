import { FigCraftError } from "./errors"

function record(value: unknown): Record<string, unknown> | undefined {
  if (!value || typeof value !== "object" || Array.isArray(value))
    return undefined
  return value as Record<string, unknown>
}

export function assertFilePolicy(tool: string, input: unknown): void {
  const value = record(input)
  const path = value?.path
  if (path !== undefined && path !== null && typeof path !== "string") {
    throw new FigCraftError(
      "figcraft_workspace_error",
      `${tool} path must be a string when provided.`
    )
  }
}
