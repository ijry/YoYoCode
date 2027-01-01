import { CodegError, ErrorCode, defineExtension } from "@spacering-net/codeg-extension"

import { FigCraftBridge } from "./bridge"
import { FigCraftError } from "./errors"
import { assertFilePolicy } from "./file-policy"
import generated from "./generated-tools.json"

const MAX_POLL_INPUT_BYTES = 4096

let bridge: FigCraftBridge | undefined

type GeneratedTool = {
  name: string
  description: string
  inputSchema: Record<string, unknown>
}

function generatedTools(): GeneratedTool[] {
  return (generated.tools ?? []) as GeneratedTool[]
}

function record(value: unknown): Record<string, unknown> | undefined {
  if (!value || typeof value !== "object" || Array.isArray(value)) return undefined
  return value as Record<string, unknown>
}

function requirePollInput(value: unknown): { frameNonce: string; conversationId?: string } {
  const input = record(value)
  const frameNonce = typeof input?.frameNonce === "string" ? input.frameNonce.trim() : ""
  if (!frameNonce) throw new FigCraftError("figcraft_invalid_result", "figcraft.bridge.poll requires frameNonce")
  const conversationId = typeof input?.conversationId === "string" ? input.conversationId.trim() || undefined : undefined
  if (JSON.stringify({ frameNonce, conversationId }).length > MAX_POLL_INPUT_BYTES) {
    throw new FigCraftError("figcraft_invalid_result", "figcraft.bridge.poll input is too large")
  }
  return { frameNonce, conversationId }
}

function requireResultInput(value: unknown) {
  const input = record(value)
  const frameNonce = typeof input?.frameNonce === "string" ? input.frameNonce.trim() : ""
  const requestId = typeof input?.requestId === "string" ? input.requestId.trim() : ""
  const result = input?.result
  if (!frameNonce || !requestId || !record(result)) {
    throw new FigCraftError("figcraft_invalid_result", "figcraft.bridge.result requires frameNonce, requestId and an MCP result")
  }
  return { frameNonce, requestId, result: result as Parameters<FigCraftBridge["complete"]>[0]["result"] }
}

function agentError(error: unknown): Error {
  if (error instanceof FigCraftError) {
    const code = error.code === "figcraft_no_frame" || error.code === "figcraft_cancelled"
      ? ErrorCode.Unavailable
      : error.code === "figcraft_busy"
        ? ErrorCode.Conflict
        : error.code === "figcraft_error"
          ? ErrorCode.InternalError
          : ErrorCode.InvalidParams
    return new CodegError(code, `${error.code}: ${error.message}`, { figcraftCode: error.code })
  }
  return error instanceof Error ? error : new Error(String(error))
}

export default defineExtension({
  activate(codeg) {
    bridge = new FigCraftBridge()
    for (const tool of generatedTools()) {
      codeg.tools.handle(tool.name, async (input, context) => {
        try {
          assertFilePolicy(tool.name, input)
          if (!bridge) throw new FigCraftError("figcraft_cancelled", "FigCraft extension is not active")
          return await bridge.call(tool.name, input, context.conversationId, context.signal)
        } catch (error) {
          throw agentError(error)
        }
      })
    }

    codeg.panels.handle("figcraft", "figcraft.bridge.poll", async (input, context) => {
      try {
        const poll = requirePollInput(input)
        if (!bridge) throw new FigCraftError("figcraft_cancelled", "FigCraft extension is not active")
        return await bridge.poll(poll, context.signal)
      } catch (error) {
        throw agentError(error)
      }
    })

    codeg.panels.handle("figcraft", "figcraft.bridge.close", async (input) => {
      const value = record(input)
      const frameNonce = typeof value?.frameNonce === "string" ? value.frameNonce.trim() : ""
      if (!frameNonce) throw agentError(new FigCraftError("figcraft_invalid_result", "figcraft.bridge.close requires frameNonce"))
      bridge?.unregister(frameNonce)
      return { ok: true }
    })

    codeg.panels.handle("figcraft", "figcraft.bridge.result", async (input) => {
      try {
        if (!bridge) throw new FigCraftError("figcraft_cancelled", "FigCraft extension is not active")
        bridge.complete(requireResultInput(input))
        return { ok: true }
      } catch (error) {
        throw agentError(error)
      }
    })
  },
  deactivate() {
    bridge?.shutdown("extension deactivated")
    bridge = undefined
  },
})



