import { describe, expect, it } from "vitest"
import { createTestHost } from "@spacering-net/codeg-extension/testing"
import extension from "../src/index"

const TOOL_IDS = [
  "list_commands",
  "run_command",
  "batch",
  "create_node",
  "set_properties",
  "inspect_document",
  "get_node",
  "select",
  "export",
  "screenshot",
  "open_file",
  "save_file",
  "undo",
  "redo",
  "pointer",
  "key",
  "type_text",
  "inspect_ui",
]

async function expectPending(promise: Promise<unknown>) {
  let settled = false
  void promise.then(
    () => {
      settled = true
    },
    () => {
      settled = true
    }
  )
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

async function loadWithDesignHooks() {
  const host = createTestHost({
    grantedCapabilities: ["hooks:session", "hooks:prompt"],
  })
  await host.load(extension)
  return host
}

describe("FigCraft extension runtime", () => {
  it("injects core design guidance when a design session opens", async () => {
    const host = await loadWithDesignHooks()
    const output = await host.runHook("session.open.before", {
      agent: "codex",
      workingDir: "C:/project",
      reason: "new",
      origin: { kind: "user" },
    })
    expect(output?.instructions?.[0]).toMatch(/FigCraft|router|路由/i)
    await host.unload()
  })

  it("routes a design prompt to one hidden domain guideline", async () => {
    const host = await loadWithDesignHooks()
    const output = await host.runHook("prompt.before", {
      agent: "codex",
      kind: "prompt",
      text: "设计一个移动端登录页面",
      origin: { kind: "user" },
    })
    expect(output?.append?.[0]).toMatchObject({ visible: false })
    expect(output?.append?.[0]?.text).toMatch(/structure|结构/i)
    expect(output?.append?.[0]?.text).toMatch(/mobile|移动/i)
    await expect(
      host.runHook("prompt.before", {
        agent: "codex",
        kind: "prompt",
        text: "修复 Rust 编译错误",
        origin: { kind: "user" },
      })
    ).resolves.toBeNull()
    await host.unload()
  })
  it("announces all generated tools and the FigCraft panel handler", async () => {
    const host = await load()
    expect(host.initializeResult?.handlers.tools).toEqual(TOOL_IDS)
    expect(host.initializeResult?.handlers.panels).toEqual(["figcraft"])
    await host.unload()
  })

  it("completes a tool call through poll and result panel requests", async () => {
    const host = await load()
    const poll = host.requestPanel("figcraft", "figcraft.bridge.poll", {
      frameNonce: "frame-a",
      conversationId: "conversation-1",
    })
    await expectPending(poll)
    const toolCall = host.callTool("inspect_document", {}, "conversation-1")
    const delivered = (await poll) as {
      requestId: string
      tool: string
      input: unknown
    }
    expect(delivered).toMatchObject({ tool: "inspect_document", input: {} })
    await host.requestPanel("figcraft", "figcraft.bridge.result", {
      frameNonce: "frame-a",
      requestId: delivered.requestId,
      result: result("document"),
    })
    await expect(toolCall).resolves.toEqual(result("document"))
    await host.unload()
  })

  it("returns figcraft_no_frame before any frame polls", async () => {
    const host = await load()
    await expect(
      host.callTool("inspect_document", {}, "conversation-1")
    ).rejects.toMatchObject({
      code: -32004,
      data: { figcraftCode: "figcraft_no_frame" },
    })
    await host.unload()
  })

  it("releases a cancelled tool call so the frame has no stale work", async () => {
    const host = await load()
    const poll = host.requestPanel("figcraft", "figcraft.bridge.poll", {
      frameNonce: "frame-a",
      conversationId: "conversation-1",
    })
    await expectPending(poll)
    const abort = new AbortController()
    const toolCall = host.callTool("inspect_document", {}, "conversation-1", {
      signal: abort.signal,
    })
    const delivered = (await poll) as { requestId: string }
    abort.abort()
    await expect(toolCall).rejects.toThrow()
    const nextAbort = new AbortController()
    const nextPoll = host.requestPanel(
      "figcraft",
      "figcraft.bridge.poll",
      { frameNonce: "frame-a", conversationId: "conversation-1" },
      undefined,
      { signal: nextAbort.signal }
    )
    nextAbort.abort()
    await expect(nextPoll).rejects.toThrow()
    expect(delivered.requestId).toBeTruthy()
    await host.unload()
  })

  it("unloads without hanging a waiting poll or active tool", async () => {
    const host = await load()
    const firstPoll = host.requestPanel("figcraft", "figcraft.bridge.poll", {
      frameNonce: "frame-a",
      conversationId: "conversation-1",
    })
    await expectPending(firstPoll)
    const toolCall = host.callTool("inspect_document", {}, "conversation-1")
    const delivered = (await firstPoll) as { requestId: string }
    const waitingPoll = host.requestPanel("figcraft", "figcraft.bridge.poll", {
      frameNonce: "frame-a",
      conversationId: "conversation-1",
    })
    await expectPending(waitingPoll)
    await host.unload()
    await expect(toolCall).rejects.toThrow()
    await expect(waitingPoll).rejects.toThrow()
    expect(delivered.requestId).toBeTruthy()
  })

  it("routes workspace-backed file tools through a live frame", async () => {
    const host = await load()
    await expect(
      host.callTool("open_file", { path: "design.figcraft" }, "conversation-1")
    ).rejects.toThrow(/figcraft_no_frame/)
    await host.unload()
  })

  it("rejects malformed frame results without resolving the tool", async () => {
    const host = await load()
    const firstPoll = host.requestPanel("figcraft", "figcraft.bridge.poll", {
      frameNonce: "frame-a",
      conversationId: "conversation-1",
    })
    await expectPending(firstPoll)
    const toolCall = host.callTool("inspect_document", {}, "conversation-1")
    const delivered = (await firstPoll) as { requestId: string }
    await expect(
      host.requestPanel("figcraft", "figcraft.bridge.result", {
        frameNonce: "frame-a",
        requestId: delivered.requestId,
        result: { isError: false },
      })
    ).rejects.toThrow(/figcraft_invalid_result/)
    await expect(toolCall).rejects.toThrow(/figcraft_invalid_result/)
    await host.unload()
  })
})
