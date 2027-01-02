import { describe, expect, it } from "vitest"

import {
  startFigCraftFrame,
  type FrameLike,
  type WindowLike,
} from "../src/frame-bridge"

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
        return {
          requestId: "request-1",
          tool: "inspect_document",
          input: { depth: 1 },
        }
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
  return {
    frame,
    requests,
    context,
    listeners,
    revoke: () => {
      revoked = true
      for (const listener of revokedListeners) listener()
    },
  }
}

describe("FigCraft frame runtime", () => {
  it("reads theme/language and routes file operations through the frame", async () => {
    const fx = frameFixture()
    ;(fx.frame as unknown as FrameLike).request = async <T = unknown>(
      name: string,
      input: unknown
    ): Promise<T> => {
      fx.requests.push({ name, input })
      if (name === "figcraft.bridge.poll") {
        return null as T
      }
      if (name === "figcraft.files.defaultPath")
        return { path: "C:/work/.yoyocode/figcraft/Card.figcraft" } as T
      if (name === "figcraft.files.write")
        return {
          path: "C:/work/.yoyocode/figcraft/Card.figcraft",
          bytes: 3,
        } as T
      if (name === "figcraft.files.read")
        return {
          path: "C:/work/Card.figcraft",
          name: "Card.figcraft",
          dataBase64: "YWJj",
        } as T
      return { ok: true } as T
    }
    const win = {
      __otoolsMcp: {
        async call() {
          return { content: [{ type: "text", text: "ok" }] }
        },
        async listTools() {
          return [{ name: "inspect_document" }]
        },
      },
      dispatchEvent() {},
    } as unknown as WindowLike
    const stop = await startFigCraftFrame(
      async () => fx.frame as unknown as FrameLike,
      win
    )
    expect(win.figcraftOtools!.theme()).toBe("dark")
    expect(win.figcraftOtools!.language()).toBe("zh-CN")
    await expect(win.figcraftOtools!.pickSavePath("Card")).resolves.toBe(
      "C:/work/.yoyocode/figcraft/Card.figcraft"
    )
    await expect(
      win.figcraftOtools!.writeHostFile(
        "C:/work/.yoyocode/figcraft/Card.figcraft",
        "YWJj"
      )
    ).resolves.toMatchObject({ bytes: 3 })
    expect(fx.requests).toEqual(
      expect.arrayContaining([
        expect.objectContaining({
          name: "figcraft.files.defaultPath",
          input: expect.objectContaining({
            conversationId: "conversation-1",
            fallbackName: "Card",
          }),
        }),
        expect.objectContaining({
          name: "figcraft.files.write",
          input: expect.objectContaining({
            conversationId: "conversation-1",
            dataBase64: "YWJj",
          }),
        }),
      ])
    )
    stop()
  })

  it("preloads an agent open_file through the delivered-file queue", async () => {
    const requests: Array<{ name: string; input: unknown }> = []
    let polls = 0
    const context = {
      theme: { mode: "dark" },
      locale: "zh-CN",
      conversation: { conversationId: "conversation-1" },
    }
    const frame = {
      context,
      revoked: false,
      async request(name: string, input: unknown) {
        requests.push({ name, input })
        if (name === "figcraft.bridge.poll") {
          polls += 1
          return polls === 1
            ? {
                requestId: "open-1",
                tool: "open_file",
                input: { path: "design.figcraft" },
              }
            : null
        }
        if (name === "figcraft.files.read")
          return {
            path: "C:/work/design.figcraft",
            name: "design.figcraft",
            dataBase64: "ZmlsZQ==",
          }
        return { ok: true }
      },
      onContext() {
        return { dispose() {} }
      },
      onRevoked() {
        return { dispose() {} }
      },
    }
    const calls: Array<[string, unknown]> = []
    const win = {
      __otoolsMcp: {
        async call(name: string, input: unknown) {
          calls.push([name, input])
          return { content: [{ type: "text", text: "opened" }] }
        },
        async listTools() {
          return []
        },
      },
      dispatchEvent() {
        win.figcraftOtools!.takeDelivered!()
      },
    } as unknown as WindowLike
    const stop = await startFigCraftFrame(
      async () => frame as unknown as FrameLike,
      win
    )
    await new Promise((resolve) => setTimeout(resolve, 10))
    expect(calls).toEqual([["open_file", { path: "design.figcraft" }]])
    expect(requests).toEqual(
      expect.arrayContaining([
        expect.objectContaining({
          name: "figcraft.files.read",
          input: { conversationId: "conversation-1", path: "design.figcraft" },
        }),
        expect.objectContaining({
          name: "figcraft.bridge.result",
          input: expect.objectContaining({ requestId: "open-1" }),
        }),
      ])
    )
    stop()
  })

  it("waits for WASM MCP exports and forwards the exact tool call result", async () => {
    const fx = frameFixture()
    const calls: Array<[string, unknown]> = []
    const win = {
      __otoolsMcp: {
        async call(name: string, input: unknown) {
          calls.push([name, input])
          return { content: [{ type: "text", text: "document" }] }
        },
        async listTools() {
          return [{ name: "inspect_document" }]
        },
      },
    } as unknown as WindowLike
    const stop = await startFigCraftFrame(
      async () => fx.frame as unknown as FrameLike,
      win
    )
    expect(await win.__otoolsMcp!.listTools!()).toEqual([
      { name: "inspect_document" },
    ])
    await new Promise((resolve) => setTimeout(resolve, 0))
    expect(calls).toEqual([["inspect_document", { depth: 1 }]])
    expect(fx.requests[0]).toMatchObject({
      name: "figcraft.bridge.poll",
      input: {
        frameNonce: expect.any(String),
        conversationId: "conversation-1",
      },
    })
    expect(fx.requests[1]).toMatchObject({
      name: "figcraft.bridge.result",
      input: {
        requestId: "request-1",
        result: { content: [{ type: "text", text: "document" }] },
      },
    })
    stop()
  })

  it("stops polling and does not send a late result after revocation", async () => {
    const fx = frameFixture()
    let resolveCall!: (value: unknown) => void
    const win = {
      __otoolsMcp: {
        async call() {
          return await new Promise((resolve) => {
            resolveCall = resolve
          })
        },
        async listTools() {
          return []
        },
      },
    } as unknown as WindowLike
    const stop = await startFigCraftFrame(
      async () => fx.frame as unknown as FrameLike,
      win
    )
    fx.revoke()
    resolveCall({ content: [{ type: "text", text: "late" }] })
    await new Promise((resolve) => setTimeout(resolve, 0))
    expect(
      fx.requests.some((request) => request.name === "figcraft.bridge.result")
    ).toBe(false)
    expect(
      fx.requests.some((request) => request.name === "figcraft.bridge.close")
    ).toBe(true)
    stop()
  })
})
