import { describe, expect, it } from "vitest"
import { createTestHost } from "@spacering-net/codeg-extension/testing"
import extension from "../src/index"

const TOOL_IDS = ["list_commands", "run_command", "batch", "create_node", "set_properties", "inspect_document", "get_node", "select", "export", "screenshot", "open_file", "save_file", "undo", "redo", "pointer", "key", "type_text", "inspect_ui"]

async function expectPending(promise: Promise<unknown>) {
  let settled = false
  void promise.then(() => { settled = true }, () => { settled = true })
  await Promise.resolve()
  expect(settled).toBe(false)
}

function result(text = "ok") {
  return { content: [{ type: "text", text }] }
}

async function load() {
  const host = createTestHost()
  await host.load(extension)
  return host
}

describe("FigCraft extension runtime", () => {
  it("announces all generated tools and the FigCraft panel handler", async () => {
    const host = await load()
    expect(host.initializeResult?.handlers.tools).toEqual(TOOL_IDS)
    expect(host.initializeResult?.handlers.panels).toEqual(["figcraft"])
    await host.unload()
  })

  it("completes a tool call through poll and result panel requests", async () => {
    const host = await load()
    const poll = host.requestPanel("figcraft", "figcraft.bridge.poll", { frameNonce: "frame-a", conversationId: "conversation-1" })
    await expectPending(poll)
    const toolCall = host.callTool("inspect_document", {}, "conversation-1")
    const delivered = await poll as { requestId: string; tool: string; input: unknown }
    expect(delivered).toMatchObject({ tool: "inspect_document", input: {} })
    await host.requestPanel("figcraft", "figcraft.bridge.result", { frameNonce: "frame-a", requestId: delivered.requestId, result: result("document") })
    await expect(toolCall).resolves.toEqual(result("document"))
    await host.unload()
  })

  it("returns figcraft_no_frame before any frame polls", async () => {
    const host = await load()
    await expect(host.callTool("inspect_document", {}, "conversation-1")).rejects.toMatchObject({ code: -32004, data: { figcraftCode: "figcraft_no_frame" } })
    await host.unload()
  })

  it("releases a cancelled tool call so the frame has no stale work", async () => {
    const host = await load()
    const poll = host.requestPanel("figcraft", "figcraft.bridge.poll", { frameNonce: "frame-a", conversationId: "conversation-1" })
    await expectPending(poll)
    const abort = new AbortController()
    const toolCall = host.callTool("inspect_document", {}, "conversation-1", { signal: abort.signal })
    const delivered = await poll as { requestId: string }
    abort.abort()
    await expect(toolCall).rejects.toThrow()
    const nextAbort = new AbortController()
    const nextPoll = host.requestPanel("figcraft", "figcraft.bridge.poll", { frameNonce: "frame-a", conversationId: "conversation-1" }, undefined, { signal: nextAbort.signal })
    nextAbort.abort()
    await expect(nextPoll).rejects.toThrow()
    expect(delivered.requestId).toBeTruthy()
    await host.unload()
  })

  it("unloads without hanging a waiting poll or active tool", async () => {
    const host = await load()
    const firstPoll = host.requestPanel("figcraft", "figcraft.bridge.poll", { frameNonce: "frame-a", conversationId: "conversation-1" })
    await expectPending(firstPoll)
    const toolCall = host.callTool("inspect_document", {}, "conversation-1")
    const delivered = await firstPoll as { requestId: string }
    const waitingPoll = host.requestPanel("figcraft", "figcraft.bridge.poll", { frameNonce: "frame-a", conversationId: "conversation-1" })
    await expectPending(waitingPoll)
    await host.unload()
    await expect(toolCall).rejects.toThrow()
    await expect(waitingPoll).rejects.toThrow()
    expect(delivered.requestId).toBeTruthy()
  })

  it("rejects unsupported file tools before a frame poll", async () => {
    const host = await load()
    await expect(host.callTool("open_file", { path: "C:/design.figcraft" }, "conversation-1")).rejects.toThrow(/figcraft_unsupported_file_io/)
    const abort = new AbortController()
    const poll = host.requestPanel("figcraft", "figcraft.bridge.poll", { frameNonce: "frame-a", conversationId: "conversation-1" }, undefined, { signal: abort.signal })
    abort.abort()
    await expect(poll).rejects.toThrow()
    await host.unload()
  })

  it("rejects malformed frame results without resolving the tool", async () => {
    const host = await load()
    const firstPoll = host.requestPanel("figcraft", "figcraft.bridge.poll", { frameNonce: "frame-a", conversationId: "conversation-1" })
    await expectPending(firstPoll)
    const toolCall = host.callTool("inspect_document", {}, "conversation-1")
    const delivered = await firstPoll as { requestId: string }
    await expect(host.requestPanel("figcraft", "figcraft.bridge.result", { frameNonce: "frame-a", requestId: delivered.requestId, result: { isError: false } })).rejects.toThrow(/figcraft_invalid_result/)
    await expect(toolCall).rejects.toThrow(/figcraft_invalid_result/)
    await host.unload()
  })
})
