import { randomUUID } from "node:crypto"

import { FigCraftError } from "./errors"

const DEFAULT_POLL_TIMEOUT_MS = 25_000
const DEFAULT_CALL_TIMEOUT_MS = 25_000
const DEFAULT_MAX_CALLS_PER_FRAME = 8
const FRAME_LIVE_FOR_MS = 60_000
const MAX_RESULT_BYTES = 4 * 1024 * 1024 - 4096

export interface FigCraftMcpResult {
  content: readonly Record<string, unknown>[]
  isError?: boolean
  structuredContent?: unknown
  [key: string]: unknown
}

export interface FigCraftPollInput {
  frameNonce: string
  conversationId?: string
}

export interface FigCraftResultInput {
  frameNonce: string
  requestId: string
  result: FigCraftMcpResult
}

export interface FigCraftToolCall {
  requestId: string
  tool: string
  input: unknown
}

export interface FigCraftBridgeOptions {
  now?: () => number
  pollTimeoutMs?: number
  callTimeoutMs?: number
  maxQueuedCallsPerFrame?: number
}

interface Deferred<T> {
  promise: Promise<T>
  resolve(value: T): void
  reject(reason: unknown): void
}

interface PendingCall {
  readonly call: FigCraftToolCall
  readonly completion: Deferred<FigCraftMcpResult>
  readonly timer: ReturnType<typeof setTimeout>
  readonly signal: AbortSignal
  readonly abort: () => void
}

interface PollWaiter {
  readonly deferred: Deferred<FigCraftToolCall | null>
  readonly timer: ReturnType<typeof setTimeout>
  readonly signal: AbortSignal
  readonly abort: () => void
}

interface FrameState {
  readonly frameNonce: string
  conversationId?: string
  lastSeen: number
  active?: PendingCall
  queued: PendingCall[]
  waiter?: PollWaiter
}

function deferred<T>(): Deferred<T> {
  let resolve!: (value: T) => void
  let reject!: (reason: unknown) => void
  const promise = new Promise<T>((yes, no) => {
    resolve = yes
    reject = no
  })
  return { promise, resolve, reject }
}

function cancelled(message: string) {
  return new FigCraftError("figcraft_cancelled", message)
}

function validResult(value: unknown): value is FigCraftMcpResult {
  if (!value || typeof value !== "object" || Array.isArray(value)) return false
  const result = value as Record<string, unknown>
  if (!Array.isArray(result.content)) return false
  if (
    !result.content.every(
      (item) => item && typeof item === "object" && !Array.isArray(item)
    )
  ) {
    return false
  }
  return result.isError === undefined || typeof result.isError === "boolean"
}

export class FigCraftBridge {
  private readonly frames = new Map<string, FrameState>()
  private readonly now: () => number
  private readonly pollTimeoutMs: number
  private readonly callTimeoutMs: number
  private readonly maxCallsPerFrame: number
  private stopped = false

  constructor(options: FigCraftBridgeOptions = {}) {
    this.now = options.now ?? Date.now
    this.pollTimeoutMs = options.pollTimeoutMs ?? DEFAULT_POLL_TIMEOUT_MS
    this.callTimeoutMs = options.callTimeoutMs ?? DEFAULT_CALL_TIMEOUT_MS
    this.maxCallsPerFrame =
      options.maxQueuedCallsPerFrame ?? DEFAULT_MAX_CALLS_PER_FRAME
  }

  poll(
    input: FigCraftPollInput,
    signal: AbortSignal
  ): Promise<FigCraftToolCall | null> {
    if (this.stopped)
      return Promise.reject(cancelled("FigCraft bridge is shut down"))
    const frameNonce = input?.frameNonce?.trim()
    if (!frameNonce) {
      return Promise.reject(
        new FigCraftError("figcraft_invalid_result", "frameNonce is required")
      )
    }
    if (signal.aborted)
      return Promise.reject(cancelled("FigCraft frame poll was cancelled"))

    const frame = this.getOrCreateFrame(frameNonce)
    frame.conversationId = input.conversationId?.trim() || undefined
    frame.lastSeen = this.now()
    if (frame.waiter) {
      return Promise.reject(
        new FigCraftError("figcraft_busy", "frame already has an active poll")
      )
    }

    if (frame.queued.length > 0 && !frame.active) {
      const pending = frame.queued.shift()!
      this.activate(frame, pending)
      return Promise.resolve(pending.call)
    }

    const waiting = deferred<FigCraftToolCall | null>()
    // eslint-disable-next-line prefer-const
    let waiter!: PollWaiter
    const cleanup = () => {
      clearTimeout(waiter.timer)
      signal.removeEventListener("abort", waiter.abort)
      if (frame.waiter === waiter) frame.waiter = undefined
    }
    const abort = () => {
      cleanup()
      waiting.reject(cancelled("FigCraft frame poll was cancelled"))
    }
    const timer = setTimeout(() => {
      cleanup()
      waiting.resolve(null)
    }, this.pollTimeoutMs)
    waiter = { deferred: waiting, timer, signal, abort }
    frame.waiter = waiter
    signal.addEventListener("abort", abort, { once: true })
    if (signal.aborted) abort()
    return waiting.promise
  }

  call(
    tool: string,
    input: unknown,
    conversationId: string | undefined,
    signal: AbortSignal
  ): Promise<FigCraftMcpResult> {
    if (this.stopped)
      return Promise.reject(cancelled("FigCraft bridge is shut down"))
    if (signal.aborted)
      return Promise.reject(cancelled("FigCraft tool call was cancelled"))
    const cleanTool = tool.trim()
    if (!cleanTool) {
      return Promise.reject(
        new FigCraftError("figcraft_invalid_result", "tool name is required")
      )
    }
    const frame = this.selectFrame(conversationId)
    if (!frame) {
      return Promise.reject(
        new FigCraftError(
          "figcraft_no_frame",
          "Open the FigCraft panel and retry the design tool."
        )
      )
    }
    const pendingCount = (frame.active ? 1 : 0) + frame.queued.length
    if (pendingCount >= this.maxCallsPerFrame) {
      return Promise.reject(
        new FigCraftError(
          "figcraft_busy",
          "FigCraft has too many queued tool calls."
        )
      )
    }

    const requestId = randomUUID()
    const completion = deferred<FigCraftMcpResult>()
    // eslint-disable-next-line prefer-const
    let pending!: PendingCall
    const finish = () => {
      clearTimeout(pending.timer)
      signal.removeEventListener("abort", pending.abort)
    }
    const abort = () => {
      finish()
      this.removePending(frame, pending)
      completion.reject(cancelled("FigCraft tool call was cancelled"))
    }
    const timer = setTimeout(() => {
      finish()
      this.removePending(frame, pending)
      completion.reject(
        new FigCraftError(
          "figcraft_error",
          `FigCraft tool ${cleanTool} did not return within ${this.callTimeoutMs} ms.`
        )
      )
    }, this.callTimeoutMs)
    pending = {
      call: { requestId, tool: cleanTool, input },
      completion,
      timer,
      signal,
      abort,
    }
    frame.queued.push(pending)
    signal.addEventListener("abort", abort, { once: true })
    this.deliverNext(frame)
    return completion.promise
  }

  complete(input: FigCraftResultInput): void {
    const frame = this.frames.get(input?.frameNonce)
    const pending = frame?.active
    if (!frame || !pending || pending.call.requestId !== input.requestId) {
      throw new FigCraftError(
        "figcraft_stale_result",
        "FigCraft result has no matching live request."
      )
    }
    if (!validResult(input.result)) {
      const error = new FigCraftError(
        "figcraft_invalid_result",
        "FigCraft returned an invalid MCP result."
      )
      this.failActive(frame, pending, error)
      throw error
    }
    let serialized: string
    try {
      serialized = JSON.stringify(input.result)
    } catch {
      const error = new FigCraftError(
        "figcraft_invalid_result",
        "FigCraft returned a non-serializable MCP result."
      )
      this.failActive(frame, pending, error)
      throw error
    }
    if (Buffer.byteLength(serialized, "utf8") > MAX_RESULT_BYTES) {
      const error = new FigCraftError(
        "figcraft_result_too_large",
        "FigCraft result exceeds the 4 MiB extension message limit."
      )
      this.failActive(frame, pending, error)
      throw error
    }
    clearTimeout(pending.timer)
    pending.signal.removeEventListener("abort", pending.abort)
    frame.active = undefined
    pending.completion.resolve(input.result)
    this.deliverNext(frame)
  }

  unregister(frameNonce: string): void {
    const frame = this.frames.get(frameNonce)
    if (!frame) return
    const error = cancelled("FigCraft frame was closed or revoked")
    if (frame.waiter) {
      const waiter = frame.waiter
      clearTimeout(waiter.timer)
      waiter.signal.removeEventListener("abort", waiter.abort)
      frame.waiter = undefined
      waiter.deferred.reject(error)
    }
    if (frame.active) this.failActive(frame, frame.active, error)
    for (const pending of frame.queued.splice(0))
      this.failPending(pending, error)
    this.frames.delete(frameNonce)
  }

  shutdown(reason = "FigCraft bridge is shut down"): void {
    if (this.stopped) return
    this.stopped = true
    for (const frameNonce of [...this.frames.keys()]) {
      const frame = this.frames.get(frameNonce)
      if (!frame) continue
      const error = cancelled(reason)
      if (frame.waiter) {
        const waiter = frame.waiter
        clearTimeout(waiter.timer)
        waiter.signal.removeEventListener("abort", waiter.abort)
        frame.waiter = undefined
        waiter.deferred.reject(error)
      }
      if (frame.active) this.failActive(frame, frame.active, error)
      for (const pending of frame.queued.splice(0))
        this.failPending(pending, error)
    }
    this.frames.clear()
  }

  private getOrCreateFrame(frameNonce: string): FrameState {
    let frame = this.frames.get(frameNonce)
    if (!frame) {
      frame = { frameNonce, lastSeen: this.now(), queued: [] }
      this.frames.set(frameNonce, frame)
    }
    return frame
  }

  private selectFrame(conversationId?: string): FrameState | undefined {
    const now = this.now()
    const live = [...this.frames.values()].filter(
      (frame) => now - frame.lastSeen <= FRAME_LIVE_FOR_MS
    )
    if (live.length === 0) return undefined
    const conversation = conversationId?.trim()
    if (conversation) {
      const match = live.filter(
        (frame) => frame.conversationId === conversation
      )
      if (match.length > 0)
        return match.sort((a, b) => b.lastSeen - a.lastSeen)[0]
    }
    return live.sort((a, b) => b.lastSeen - a.lastSeen)[0]
  }

  private activate(frame: FrameState, pending: PendingCall): void {
    frame.active = pending
    if (!frame.waiter) return
    const waiter = frame.waiter
    clearTimeout(waiter.timer)
    waiter.signal.removeEventListener("abort", waiter.abort)
    frame.waiter = undefined
    waiter.deferred.resolve(pending.call)
  }

  private deliverNext(frame: FrameState): void {
    if (frame.active || !frame.waiter || frame.queued.length === 0) return
    this.activate(frame, frame.queued.shift()!)
  }

  private removePending(frame: FrameState, pending: PendingCall): void {
    if (frame.active === pending) {
      frame.active = undefined
      this.deliverNext(frame)
      return
    }
    frame.queued = frame.queued.filter((candidate) => candidate !== pending)
  }

  private failPending(pending: PendingCall, error: FigCraftError): void {
    clearTimeout(pending.timer)
    pending.signal.removeEventListener("abort", pending.abort)
    pending.completion.reject(error)
  }

  private failActive(
    frame: FrameState,
    pending: PendingCall,
    error: FigCraftError
  ): void {
    if (frame.active !== pending) return
    frame.active = undefined
    this.failPending(pending, error)
    this.deliverNext(frame)
  }
}
