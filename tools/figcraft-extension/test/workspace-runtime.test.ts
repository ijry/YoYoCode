import { mkdtemp, rm } from "node:fs/promises"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { describe, expect, it } from "vitest"
import { createTestHost } from "@spacering-net/codeg-extension/testing"
import extension from "../src/index"

const capabilities = ["conversations:read", "folders:read"] as const

async function load() {
  const host = createTestHost({ grantedCapabilities: [...capabilities] })
  await host.load(extension)
  return host
}

async function workspace() {
  return mkdtemp(join(tmpdir(), "figcraft-runtime-"))
}

describe("FigCraft workspace file handlers", () => {
  it("writes and reads through the current conversation workspace", async () => {
    const root = await workspace()
    const host = await load()
    host.mock("conversations/get", {
      id: "conversation-1",
      folderId: "folder-1",
      agent: "codex",
      status: "completed",
      kind: "regular",
      messageCount: 0,
      createdAt: 0,
      updatedAt: 0,
    })
    host.mock("folders/get", {
      id: "folder-1",
      name: "project",
      path: root,
      lastOpenedAt: 0,
    })
    const dataBase64 = Buffer.from("figcraft bytes").toString("base64")

    const saved = await host.requestPanel("figcraft", "figcraft.files.write", {
      conversationId: "conversation-1",
      path: "designs/card.figcraft",
      dataBase64,
      fallbackName: "Card",
    })
    expect(saved).toMatchObject({
      path: join(root, "designs", "card.figcraft"),
      bytes: 14,
    })

    const loaded = await host.requestPanel("figcraft", "figcraft.files.read", {
      conversationId: "conversation-1",
      path: "designs/card.figcraft",
    })
    expect(loaded).toMatchObject({
      path: join(root, "designs", "card.figcraft"),
      dataBase64,
    })
    await host.unload()
    await rm(root, { recursive: true, force: true })
  })

  it("rejects a file request without a conversation id", async () => {
    const host = await load()
    await expect(
      host.requestPanel("figcraft", "figcraft.files.defaultPath", {
        fallbackName: "Card",
      })
    ).rejects.toThrow(/conversation id/)
    await host.unload()
  })
})
