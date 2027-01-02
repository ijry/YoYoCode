import { describe, expect, it } from "vitest"

import { assertFilePolicy } from "../src/file-policy"

describe("FigCraft file policy", () => {
  it("allows workspace-backed open, save and path export requests", () => {
    expect(() =>
      assertFilePolicy("open_file", { path: "design.figcraft" })
    ).not.toThrow()
    expect(() =>
      assertFilePolicy("save_file", { path: "design.figcraft" })
    ).not.toThrow()
    expect(() =>
      assertFilePolicy("export", { format: "png", path: "out.png" })
    ).not.toThrow()
    expect(() =>
      assertFilePolicy("screenshot", { path: "screen.png" })
    ).not.toThrow()
  })

  it("allows inline export, screenshot and canvas operations", () => {
    expect(() => assertFilePolicy("export", { format: "png" })).not.toThrow()
    expect(() =>
      assertFilePolicy("export", { format: "svg", path: "" })
    ).not.toThrow()
    expect(() => assertFilePolicy("screenshot", {})).not.toThrow()
    expect(() => assertFilePolicy("inspect_document", {})).not.toThrow()
    expect(() => assertFilePolicy("batch", { commands: [] })).not.toThrow()
  })

  it("rejects non-string paths instead of guessing file intent", () => {
    expect(() => assertFilePolicy("open_file", { path: 7 })).toThrow(
      /path must be a string/
    )
    expect(() =>
      assertFilePolicy("export", { path: { path: "C:/out.png" } })
    ).toThrow(/path must be a string/)
  })
})
