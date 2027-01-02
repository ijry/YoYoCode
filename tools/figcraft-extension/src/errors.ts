export type FigCraftErrorCode =
  | "figcraft_no_frame"
  | "figcraft_busy"
  | "figcraft_cancelled"
  | "figcraft_stale_result"
  | "figcraft_invalid_result"
  | "figcraft_result_too_large"
  | "figcraft_unsupported_file_io"
  | "figcraft_workspace_error"
  | "figcraft_error"

export class FigCraftError extends Error {
  readonly code: FigCraftErrorCode

  constructor(code: FigCraftErrorCode, message: string) {
    super(message)
    this.name = "FigCraftError"
    this.code = code
  }
}
