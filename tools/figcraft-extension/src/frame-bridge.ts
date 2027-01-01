import { FigCraftError } from "./errors"

type FrameLike = {
  context: { conversation?: { conversationId: string }; [key: string]: unknown }
  readonly revoked: boolean
  request<T = unknown>(name: string, input?: unknown): Promise<T>
  onContext(listener: (context: FrameLike["context"]) => void): { dispose(): void }
  onRevoked(listener: () => void): { dispose(): void }
}

type WindowLike = {
  __otoolsMcp?: {
    listTools?: () => Promise<unknown>
    call?: (name: string, input: unknown) => Promise<unknown>
  }
  figcraftOtools?: {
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

export async function startFigCraftFrame(
  connect: () => Promise<FrameLike>,
  window: WindowLike
): Promise<() => void> {
  const frame = await connect()
  let stopped = false
  let context = frame.context
  const nonce = typeof crypto !== "undefined" && typeof crypto.randomUUID === "function"
    ? crypto.randomUUID()
    : `figcraft-${Date.now()}-${Math.random().toString(16).slice(2)}`
  const contextSubscription = frame.onContext((next) => { context = next })
  const revokedSubscription = frame.onRevoked(() => { stopped = true })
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
        const result = await window.__otoolsMcp?.call?.(call.tool, call.input)
        if (stopped || frame.revoked) continue
        await frame.request("figcraft.bridge.result", { frameNonce: nonce, requestId: call.requestId, result })
      } catch {
        if (stopped || frame.revoked) break
      }
    }
  }
  void run()
  return () => {
    stopped = true
    contextSubscription.dispose()
    revokedSubscription.dispose()
  }
}


