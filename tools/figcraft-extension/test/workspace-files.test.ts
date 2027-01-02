import { mkdtemp, readFile, rm, stat } from "node:fs/promises"
import { tmpdir } from "node:os"
import { join, resolve } from "node:path"
import { afterEach, describe, expect, it } from "vitest"

import {
  readWorkspaceFile,
  resolveWorkspacePath,
  workspaceDefaultPath,
  writeWorkspaceFile,
} from "../src/workspace-files"

const tempDirs: string[] = []

afterEach(async () => {
  await Promise.all(
    tempDirs.splice(0).map((dir) => rm(dir, { recursive: true, force: true }))
  )
})

async function workspace() {
  const dir = await mkdtemp(join(tmpdir(), "figcraft-workspace-"))
  tempDirs.push(dir)
  return resolve(dir)
}

describe("workspace file bridge", () => {
  it("defaults designs under .yoyocode/figcraft", async () => {
    const root = await workspace()
    expect(workspaceDefaultPath(root, "Landing Page")).toBe(
      join(root, ".yoyocode", "figcraft", "Landing-Page.figcraft")
    )
  })

  it("accepts relative paths but confines them to the workspace", async () => {
    const root = await workspace()
    expect(resolveWorkspacePath(root, "designs/card.figcraft", "Card")).toBe(
      join(root, "designs", "card.figcraft")
    )
    expect(() =>
      resolveWorkspacePath(root, "../outside.figcraft", "Card")
    ).toThrow(/outside workspace/)
    expect(() =>
      resolveWorkspacePath(root, join(tmpdir(), "outside.figcraft"), "Card")
    ).toThrow(/outside workspace/)
  })

  it("writes and reads base64 bytes atomically", async () => {
    const root = await workspace()
    const bytes = Buffer.from("figcraft-design\0bytes", "utf8").toString(
      "base64"
    )
    const saved = await writeWorkspaceFile(
      root,
      "designs/card.figcraft",
      bytes,
      "Card"
    )
    expect(saved.path).toBe(join(root, "designs", "card.figcraft"))
    expect(saved.bytes).toBe(Buffer.from(bytes, "base64").length)
    expect(await readFile(saved.path)).toEqual(
      Buffer.from("figcraft-design\0bytes", "utf8")
    )

    const loaded = await readWorkspaceFile(root, "designs/card.figcraft")
    expect(loaded).toEqual({
      path: saved.path,
      name: "card.figcraft",
      dataBase64: bytes,
    })
    await expect(stat(saved.path)).resolves.toBeTruthy()
  })

  it("rejects missing files", async () => {
    const root = await workspace()
    await expect(readWorkspaceFile(root, "missing.figcraft")).rejects.toThrow(
      /does not exist/
    )
  })
})
