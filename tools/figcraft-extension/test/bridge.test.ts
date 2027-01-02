import { afterEach, describe, expect, it, vi } from "vitest"

import { FigCraftError } from "../src/errors"
import { FigCraftBridge, type FigCraftMcpResult } from "../src/bridge"

afterEach(() => {
  vi.useRealTimers()
})

function result(text = "ok"): FigCraftMcpResult {
  return { content: [{ type: "text", text }] }
}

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

function controller() {
  return new AbortController()
}

describe("FigCraftBridge", () => {
  it("returns null when a frame poll reaches its 25-second budget", async () => {
    vi.useFakeTimers()
    const bridge = new FigCraftBridge()
    const poll = bridge.poll({ frameNonce: "frame-a" }, controller().signal)
    await vi.advanceTimersByTimeAsync(25_000)
    await expect(poll).resolves.toBeNull()
  })

  it("rejects a tool call when no frame has polled", async () => {
    const bridge = new FigCraftBridge()
    await expect(
      bridge.call("inspect_document", {}, undefined, controller().signal)
    ).rejects.toMatchObject({
      code: "figcraft_no_frame",
    })
  })

  it("routes a call to a live frame for the same conversation before a newer unrelated frame", async () => {
    let time = 1
    const routed = new FigCraftBridge({ now: () => time++ })
    const firstPoll = routed.poll(
      { frameNonce: "frame-a", conversationId: "conversation-a" },
      controller().signal
    )
    const secondPoll = routed.poll(
      { frameNonce: "frame-b", conversationId: "conversation-b" },
      controller().signal
    )
    const call = routed.call(
      "inspect_document",
      {},
      "conversation-a",
      controller().signal
    )

    const delivered = await firstPoll
    expect(delivered?.tool).toBe("inspect_document")
    expect(delivered?.input).toEqual({})
    await expectPending(secondPoll)
    routed.complete({
      frameNonce: "frame-a",
      requestId: delivered!.requestId,
      result: result(),
    })
    await expect(call).resolves.toEqual(result())
    routed.shutdown()
  })

  it("falls back to the newest live frame when there is no conversation match", async () => {
    const bridge = new FigCraftBridge()
    let time = 1
    const routed = new FigCraftBridge({ now: () => time++ })
    const oldPoll = routed.poll(
      { frameNonce: "frame-old", conversationId: "other" },
      controller().signal
    )
    const newestPoll = routed.poll(
      { frameNonce: "frame-new", conversationId: "different" },
      controller().signal
    )
    const call = routed.call(
      "inspect_document",
      {},
      "missing",
      controller().signal
    )

    const delivered = await newestPoll
    expect(delivered?.tool).toBe("inspect_document")
    await expectPending(oldPoll)
    routed.complete({
      frameNonce: "frame-new",
      requestId: delivered!.requestId,
      result: result(),
    })
    await expect(call).resolves.toEqual(result())
    routed.shutdown()
    bridge.shutdown()
  })

  it("queues a second call behind the active call and delivers it after completion", async () => {
    const bridge = new FigCraftBridge()
    const firstPoll = bridge.poll(
      { frameNonce: "frame-a" },
      controller().signal
    )
    const first = bridge.call(
      "inspect_document",
      {},
      undefined,
      controller().signal
    )
    const firstCall = await firstPoll
    const second = bridge.call(
      "list_commands",
      {},
      undefined,
      controller().signal
    )

    bridge.complete({
      frameNonce: "frame-a",
      requestId: firstCall!.requestId,
      result: result("first"),
    })
    await expect(first).resolves.toEqual(result("first"))
    const secondCall = await bridge.poll(
      { frameNonce: "frame-a" },
      controller().signal
    )
    expect(secondCall?.tool).toBe("list_commands")
    bridge.complete({
      frameNonce: "frame-a",
      requestId: secondCall!.requestId,
      result: result("second"),
    })
    await expect(second).resolves.toEqual(result("second"))
    bridge.shutdown()
  })

  it("rejects a frame whose active-plus-queued call count reaches the cap", async () => {
    const bridge = new FigCraftBridge({ maxQueuedCallsPerFrame: 2 })
    const initialPoll = bridge.poll(
      { frameNonce: "frame-a" },
      controller().signal
    )
    const active = bridge.call("one", {}, undefined, controller().signal)
    await initialPoll
    const queued = bridge.call("two", {}, undefined, controller().signal)
    await expect(
      bridge.call("three", {}, undefined, controller().signal)
    ).rejects.toMatchObject({
      code: "figcraft_busy",
    })
    bridge.shutdown()
    await expect(active).rejects.toBeInstanceOf(FigCraftError)
    await expect(queued).rejects.toBeInstanceOf(FigCraftError)
  })

  it("resolves exactly one matching request on complete", async () => {
    const bridge = new FigCraftBridge()
    const poll = bridge.poll({ frameNonce: "frame-a" }, controller().signal)
    const call = bridge.call(
      "inspect_document",
      {},
      undefined,
      controller().signal
    )
    const delivered = await poll
    bridge.complete({
      frameNonce: "frame-a",
      requestId: delivered!.requestId,
      result: result("done"),
    })
    await expect(call).resolves.toEqual(result("done"))
  })

  it("rejects duplicate or unknown results without resolving a newer call", async () => {
    const bridge = new FigCraftBridge()
    const firstPoll = bridge.poll(
      { frameNonce: "frame-a" },
      controller().signal
    )
    const first = bridge.call("first", {}, undefined, controller().signal)
    const firstCall = await firstPoll
    bridge.complete({
      frameNonce: "frame-a",
      requestId: firstCall!.requestId,
      result: result("first"),
    })
    await expect(first).resolves.toEqual(result("first"))

    const secondPoll = bridge.poll(
      { frameNonce: "frame-a" },
      controller().signal
    )
    const second = bridge.call("second", {}, undefined, controller().signal)
    const secondCall = await secondPoll
    expect(secondCall?.requestId).not.toBe(firstCall?.requestId)
    expect(() =>
      bridge.complete({
        frameNonce: "frame-a",
        requestId: firstCall!.requestId,
        result: result("stale"),
      })
    ).toThrow(expect.objectContaining({ code: "figcraft_stale_result" }))
    await expectPending(second)
    bridge.complete({
      frameNonce: "frame-a",
      requestId: secondCall!.requestId,
      result: result("second"),
    })
    await expect(second).resolves.toEqual(result("second"))
  })

  it("aborting a tool call rejects it and removes its in-flight request", async () => {
    const bridge = new FigCraftBridge()
    const callController = controller()
    const poll = bridge.poll({ frameNonce: "frame-a" }, controller().signal)
    const call = bridge.call(
      "inspect_document",
      {},
      undefined,
      callController.signal
    )
    const delivered = await poll

    callController.abort()

    await expect(call).rejects.toMatchObject({ code: "figcraft_cancelled" })
    expect(() =>
      bridge.complete({
        frameNonce: "frame-a",
        requestId: delivered!.requestId,
        result: result(),
      })
    ).toThrow(expect.objectContaining({ code: "figcraft_stale_result" }))
  })

  it("aborting a poll removes only its waiter and keeps its frame registered", async () => {
    const bridge = new FigCraftBridge()
    const pollController = controller()
    const poll = bridge.poll({ frameNonce: "frame-a" }, pollController.signal)
    pollController.abort()
    await expect(poll).rejects.toMatchObject({ code: "figcraft_cancelled" })

    const call = bridge.call(
      "inspect_document",
      {},
      undefined,
      controller().signal
    )
    const nextPoll = await bridge.poll(
      { frameNonce: "frame-a" },
      controller().signal
    )
    expect(nextPoll?.tool).toBe("inspect_document")
    bridge.complete({
      frameNonce: "frame-a",
      requestId: nextPoll!.requestId,
      result: result(),
    })
    await expect(call).resolves.toEqual(result())
  })

  it("unregister rejects active and queued calls and prevents later delivery", async () => {
    const bridge = new FigCraftBridge()
    const poll = bridge.poll({ frameNonce: "frame-a" }, controller().signal)
    const active = bridge.call("active", {}, undefined, controller().signal)
    await poll
    const queued = bridge.call("queued", {}, undefined, controller().signal)

    bridge.unregister("frame-a")

    await expect(active).rejects.toMatchObject({ code: "figcraft_cancelled" })
    await expect(queued).rejects.toMatchObject({ code: "figcraft_cancelled" })
    await expect(
      bridge.call("after-close", {}, undefined, controller().signal)
    ).rejects.toMatchObject({
      code: "figcraft_no_frame",
    })
  })

  it("shutdown rejects every pending poll and tool call", async () => {
    const bridge = new FigCraftBridge()
    const firstPoll = bridge.poll(
      { frameNonce: "frame-a" },
      controller().signal
    )
    const active = bridge.call("active", {}, undefined, controller().signal)
    await firstPoll
    const waitingPoll = bridge.poll(
      { frameNonce: "frame-a" },
      controller().signal
    )
    const queued = bridge.call("queued", {}, undefined, controller().signal)

    bridge.shutdown("test shutdown")

    await expect(waitingPoll).rejects.toMatchObject({
      code: "figcraft_cancelled",
    })
    await expect(active).rejects.toMatchObject({ code: "figcraft_cancelled" })
    await expect(queued).rejects.toMatchObject({ code: "figcraft_cancelled" })
  })

  it("rejects an oversized serialized result and fails the pending tool call", async () => {
    const bridge = new FigCraftBridge()
    const poll = bridge.poll({ frameNonce: "frame-a" }, controller().signal)
    const call = bridge.call("screenshot", {}, undefined, controller().signal)
    const delivered = await poll
    const large = result("x".repeat(4 * 1024 * 1024 - 4096 + 1))

    expect(() =>
      bridge.complete({
        frameNonce: "frame-a",
        requestId: delivered!.requestId,
        result: large,
      })
    ).toThrow(expect.objectContaining({ code: "figcraft_result_too_large" }))
    await expect(call).rejects.toMatchObject({
      code: "figcraft_result_too_large",
    })
  })
})
