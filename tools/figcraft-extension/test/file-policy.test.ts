import { describe, expect, it } from "vitest"

import { FigCraftError } from "../src/errors"
import { assertFilePolicy } from "../src/file-policy"

function expectFileRefused(tool: string, input: unknown) {
  expect(() => assertFilePolicy(tool, input)).toThrow(
    expect.objectContaining({ code: "figcraft_unsupported_file_io" })
  )
}

describe("FigCraft file policy", () => {
  it.each(["open_file", "save_file"])("always refuses %s in the MVP", (tool) => {
    expectFileRefused(tool, { path: "C:/design.figcraft" })
  })

  it("refuses export and screenshot requests with a filesystem path", () => {
    expectFileRefused("export", { format: "png", path: "C:/out.png" })
    expectFileRefused("screenshot", { path: "C:/screen.png" })
  })

  it("allows inline export, screenshot and canvas operations", () => {
    expect(() => assertFilePolicy("export", { format: "png" })).not.toThrow()
    expect(() => assertFilePolicy("export", { format: "svg", path: "" })).not.toThrow()
    expect(() => assertFilePolicy("screenshot", {})).not.toThrow()
    expect(() => assertFilePolicy("inspect_document", {})).not.toThrow()
    expect(() => assertFilePolicy("batch", { commands: [] })).not.toThrow()
  })

  it("does not let malformed open/save input bypass the refusal", () => {
    expectFileRefused("open_file", null)
    expectFileRefused("open_file", [])
    expectFileRefused("save_file", null)
    expectFileRefused("save_file", ["C:/out.figcraft"])
  })

  it("refuses non-string path values instead of guessing file intent", () => {
    expectFileRefused("export", { path: 7 })
    expectFileRefused("screenshot", { path: { path: "C:/screen.png" } })
  })
})
