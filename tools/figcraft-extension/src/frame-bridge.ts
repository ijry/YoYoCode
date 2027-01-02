import { FigCraftError } from "./errors"

export type FrameLike = {
  context: {
    theme?: unknown
    locale?: unknown
    conversation?: { conversationId: string } | null
  }
  readonly revoked: boolean
  request<T = unknown>(name: string, input?: unknown): Promise<T>
  onContext(listener: (context: FrameLike["context"]) => void): {
    dispose(): void
  }
  onRevoked(listener: () => void): { dispose(): void }
}

type FrameStartOptions = {
  onClosed?: (frameNonce: string) => void
}

type DeliveredFile = { path: string; name: string; dataBase64: string }

export type WindowLike = {
  dispatchEvent?: (event: Event) => boolean
  __otoolsMcp?: {
    listTools?: () => Promise<unknown>
    call?: (name: string, input: unknown) => Promise<unknown>
  }
  figcraftOtools?: {
    available?: () => boolean
    takeDelivered?: () => DeliveredFile[]
    theme: () => string
    language: () => string
    openFiles: () => Promise<unknown>
    pickSavePath: (name: string) => Promise<unknown>
    writeHostFile: (path: string, data: string) => Promise<unknown>
  }
}

function workspaceError(message: string): FigCraftError {
  return new FigCraftError("figcraft_workspace_error", message)
}

const STOPPED = Symbol("figcraft-frame-stopped")

export async function startFigCraftFrame(
  connect: () => Promise<FrameLike>,
  window: WindowLike,
  options: FrameStartOptions = {}
): Promise<() => void> {
  const frame = await connect()
  let stopped = false
  let closedNotified = false
  let resolveStopped!: () => void
  const stoppedPromise = new Promise<typeof STOPPED>((resolve) => {
    resolveStopped = () => resolve(STOPPED)
  })
  let context = frame.context
  let pendingOpenPath: string | undefined
  let delivered: DeliveredFile[] = []
  let deliveredConsumed: (() => void) | undefined
  const nonce =
    typeof crypto !== "undefined" && typeof crypto.randomUUID === "function"
      ? crypto.randomUUID()
      : `figcraft-${Date.now()}-${Math.random().toString(16).slice(2)}`
  const contextSubscription = frame.onContext((next) => {
    context = next
  })
  const notifyClosed = () => {
    if (closedNotified) return
    closedNotified = true
    options.onClosed?.(nonce)
    void frame
      .request("figcraft.bridge.close", { frameNonce: nonce })
      .catch(() => {})
  }
  const revoke = () => {
    stopped = true
    resolveStopped()
    notifyClosed()
  }
  const revokedSubscription = frame.onRevoked(revoke)
  const conversationId = () => context.conversation?.conversationId
  const dispatchOpenFilesArrived = () => {
    if (!window.dispatchEvent) return
    if (typeof Event !== "undefined")
      window.dispatchEvent(new Event("otools-open-files-arrived"))
  }
  const openFiles = async () => {
    const path = pendingOpenPath
    if (!path) return []
    const id = conversationId()
    if (!id)
      throw workspaceError("FigCraft frame is not attached to a conversation")
    const file = await frame.request<DeliveredFile>("figcraft.files.read", {
      conversationId: id,
      path,
    })
    delivered.push(file)
    const consumed = new Promise<void>((resolve) => {
      deliveredConsumed = resolve
    })
    dispatchOpenFilesArrived()
    await Promise.race([
      consumed,
      new Promise<void>((resolve) => setTimeout(resolve, 2_000)),
    ])
    return [file]
  }
  const pickSavePath = async (name: string) => {
    const id = conversationId()
    if (!id)
      throw workspaceError("FigCraft frame is not attached to a conversation")
    const result = await frame.request<{ path: string }>(
      "figcraft.files.defaultPath",
      {
        conversationId: id,
        fallbackName: name,
      }
    )
    return result.path
  }
  const writeHostFile = async (path: string, dataBase64: string) => {
    const id = conversationId()
    if (!id)
      throw workspaceError("FigCraft frame is not attached to a conversation")
    return frame.request("figcraft.files.write", {
      conversationId: id,
      path,
      dataBase64,
      fallbackName: path,
    })
  }
  window.figcraftOtools = {
    available: () => true,
    theme: () => (context.theme as { mode?: string })?.mode ?? "",
    language: () => (context.locale as string) ?? "",
    takeDelivered: () => {
      const batch = delivered
      delivered = []
      deliveredConsumed?.()
      deliveredConsumed = undefined
      return batch
    },
    openFiles,
    pickSavePath,
    writeHostFile,
  }
  const run = async () => {
    while (!stopped && !frame.revoked) {
      try {
        const call = await frame.request<{
          requestId: string
          tool: string
          input: unknown
        } | null>("figcraft.bridge.poll", {
          frameNonce: nonce,
          conversationId: context.conversation?.conversationId,
        })
        if (!call || stopped || frame.revoked) {
          if (!stopped && !frame.revoked)
            await new Promise((resolve) => setTimeout(resolve, 0))
          continue
        }
        if (call.tool === "open_file") {
          const input =
            call.input &&
            typeof call.input === "object" &&
            !Array.isArray(call.input)
              ? (call.input as Record<string, unknown>)
              : undefined
          const path = typeof input?.path === "string" ? input.path.trim() : ""
          if (path) {
            pendingOpenPath = path
            try {
              await openFiles()
            } finally {
              pendingOpenPath = undefined
            }
          }
        }
        const result = await Promise.race([
          window.__otoolsMcp?.call?.(call.tool, call.input),
          stoppedPromise,
        ])
        if (result === STOPPED || stopped || frame.revoked) break
        await frame.request("figcraft.bridge.result", {
          frameNonce: nonce,
          requestId: call.requestId,
          result,
        })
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
