import { describe, expect, it } from "vitest"

import { startFigCraftFrame } from "../src/frame-bridge"

function frameFixture() {
  const requests: Array<{ name: string; input: unknown }> = []
  let pollCount = 0
  const context = {
    theme: { mode: "dark", variables: {} },
    locale: "zh-CN",
    conversation: { conversationId: "conversation-1" },
  }
  let revoked = false
  const listeners: Array<(next: typeof context) => void> = []
  const revokedListeners: Array<() => void> = []
  const frame = {
    context,
    get revoked() {
      return revoked
    },
    async request(name: string, input: unknown) {
      requests.push({ name, input })
      if (name === "figcraft.bridge.poll") {
        pollCount += 1
        if (pollCount > 1) return null
        return { requestId: "request-1", tool: "inspect_document", input: { depth: 1 } }
      }
      return { ok: true }
    },
    onContext(listener: (next: typeof context) => void) {
      listeners.push(listener)
      return { dispose() {} }
    },
    onRevoked(listener: () => void) {
      revokedListeners.push(listener)
      return { dispose() {} }
    },
  }
  return { frame, requests, context, listeners, revoke: () => { revoked = true; for (const listener of revokedListeners) listener() } }
}

describe("FigCraft frame runtime", () => {
  it("reads theme/language from Codeg context and rejects file operations", async () => {
    const fx = frameFixture()
    const win = {
      __otoolsMcp: {
        async call() { return { content: [{ type: "text", text: "ok" }] } },
        async listTools() { return [{ name: "inspect_document" }] },
      },
    } as any
    const stop = await startFigCraftFrame(async () => fx.frame as any, win)
    expect(win.figcraftOtools.theme()).toBe("dark")
    expect(win.figcraftOtools.language()).toBe("zh-CN")
    await expect(win.figcraftOtools.openFiles()).rejects.toThrow(/figcraft_unsupported_file_io/)
    await expect(win.figcraftOtools.pickSavePath("x")).rejects.toThrow(/figcraft_unsupported_file_io/)
    await expect(win.figcraftOtools.writeHostFile("x", "y")).rejects.toThrow(/figcraft_unsupported_file_io/)
    stop()
  })

  it("waits for WASM MCP exports and forwards the exact tool call result", async () => {
    const fx = frameFixture()
    const calls: Array<[string, unknown]> = []
    const win = {
      __otoolsMcp: {
        async call(name: string, input: unknown) { calls.push([name, input]); return { content: [{ type: "text", text: "document" }] } },
        async listTools() { return [{ name: "inspect_document" }] },
      },
    } as any
    const stop = await startFigCraftFrame(async () => fx.frame as any, win)
    expect(await win.__otoolsMcp.listTools()).toEqual([{ name: "inspect_document" }])
    await new Promise((resolve) => setTimeout(resolve, 0))
    expect(calls).toEqual([["inspect_document", { depth: 1 }]])
    expect(fx.requests[0]).toMatchObject({ name: "figcraft.bridge.poll", input: { frameNonce: expect.any(String), conversationId: "conversation-1" } })
    expect(fx.requests[1]).toMatchObject({ name: "figcraft.bridge.result", input: { requestId: "request-1", result: { content: [{ type: "text", text: "document" }] } } })
    stop()
  })

  it("stops polling and does not send a late result after revocation", async () => {
    const fx = frameFixture()
    let resolveCall!: (value: unknown) => void
    const win = {
      __otoolsMcp: {
        async call() { return await new Promise((resolve) => { resolveCall = resolve }) },
        async listTools() { return [] },
      },
    } as any
    const stop = await startFigCraftFrame(async () => fx.frame as any, win)
    fx.revoke()
    resolveCall({ content: [{ type: "text", text: "late" }] })
    await new Promise((resolve) => setTimeout(resolve, 0))
    expect(fx.requests.some((request) => request.name === "figcraft.bridge.result")).toBe(false)
    expect(fx.requests.some((request) => request.name === "figcraft.bridge.close")).toBe(true)
    stop()
  })
})



