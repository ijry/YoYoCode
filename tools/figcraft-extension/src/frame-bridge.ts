import { FigCraftError } from "./errors"

type FrameLike = {
  context: { theme?: unknown; locale?: unknown; conversation?: { conversationId: string } | null }
  readonly revoked: boolean
  request<T = unknown>(name: string, input?: unknown): Promise<T>
  onContext(listener: (context: FrameLike["context"]) => void): { dispose(): void }
  onRevoked(listener: () => void): { dispose(): void }
}

type FrameStartOptions = {
  onClosed?: (frameNonce: string) => void
}

type WindowLike = {
  __otoolsMcp?: {
    listTools?: () => Promise<unknown>
    call?: (name: string, input: unknown) => Promise<unknown>
  }
  figcraftOtools?: {
    available?: () => boolean
    takeDelivered?: () => unknown
    theme: () => string
    language: () => string
    openFiles: () => Promise<unknown>
    pickSavePath: (name: string) => Promise<unknown>
    writeHostFile: (path: string, data: string) => Promise<unknown>
  }
}

function unsupported(): Promise<never> {
  return Promise.reject(new FigCraftError("figcraft_unsupported_file_io", "figcraft_unsupported_file_io: File operations are unavailable in the extension MVP."))
}

const STOPPED = Symbol("figcraft-frame-stopped")

export async function startFigCraftFrame(
  connect: () => Promise<FrameLike>,
  window: any,
  options: FrameStartOptions = {}
): Promise<() => void> {
  const frame = await connect()
  let stopped = false
  let closedNotified = false
  let resolveStopped!: () => void
  const stoppedPromise = new Promise<typeof STOPPED>((resolve) => { resolveStopped = () => resolve(STOPPED) })
  let context = frame.context
  const nonce = typeof crypto !== "undefined" && typeof crypto.randomUUID === "function"
    ? crypto.randomUUID()
    : `figcraft-${Date.now()}-${Math.random().toString(16).slice(2)}`
  const contextSubscription = frame.onContext((next) => { context = next })
  const notifyClosed = () => {
    if (closedNotified) return
    closedNotified = true
    options.onClosed?.(nonce)
    void frame.request("figcraft.bridge.close", { frameNonce: nonce }).catch(() => {})
  }
  const revoke = () => {
    stopped = true
    resolveStopped()
    notifyClosed()
  }
  const revokedSubscription = frame.onRevoked(revoke)
  window.figcraftOtools = {
    available: () => true,
    theme: () => (context.theme as { mode?: string })?.mode ?? "",
    language: () => (context.locale as string) ?? "",
    openFiles: unsupported,
    pickSavePath: unsupported,
    writeHostFile: unsupported,
  }
  const run = async () => {
    while (!stopped && !frame.revoked) {
      try {
        const call = await frame.request<{ requestId: string; tool: string; input: unknown } | null>(
          "figcraft.bridge.poll",
          { frameNonce: nonce, conversationId: context.conversation?.conversationId }
        )
        if (!call || stopped || frame.revoked) {
          if (!stopped && !frame.revoked) await new Promise((resolve) => setTimeout(resolve, 0))
          continue
        }
        const result = await Promise.race([
          window.__otoolsMcp?.call?.(call.tool, call.input),
          stoppedPromise,
        ])
        if (result === STOPPED || stopped || frame.revoked) break
        await frame.request("figcraft.bridge.result", { frameNonce: nonce, requestId: call.requestId, result })
      } catch {
        if (stopped || frame.revoked) break
      }
    }
  }
  void run()
  return () => {
    revoke()
    contextSubscription.dispose()
    revokedSubscription.dispose()
  }
}




