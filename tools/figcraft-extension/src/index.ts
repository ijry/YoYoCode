import {
  CodegError,
  ErrorCode,
  defineExtension,
} from "@spacering-net/codeg-extension"
import type { Codeg } from "@spacering-net/codeg-extension"

import { FigCraftBridge } from "./bridge"
import { FigCraftError } from "./errors"
import { assertFilePolicy } from "./file-policy"
import generated from "./generated-tools.json"
import {
  readWorkspaceFile,
  workspaceDefaultPath,
  writeWorkspaceFile,
} from "./workspace-files"
import {
  classifyDesignPrompt,
  designCoreInstructions,
  domainInstructions,
  routerInstructions,
} from "./skill-router"

const MAX_POLL_INPUT_BYTES = 4096

let bridge: FigCraftBridge | undefined
let host: Codeg | undefined

type GeneratedTool = {
  name: string
  description: string
  inputSchema: Record<string, unknown>
}

function generatedTools(): GeneratedTool[] {
  return (generated.tools ?? []) as GeneratedTool[]
}

function record(value: unknown): Record<string, unknown> | undefined {
  if (!value || typeof value !== "object" || Array.isArray(value))
    return undefined
  return value as Record<string, unknown>
}

function requirePollInput(value: unknown): {
  frameNonce: string
  conversationId?: string
} {
  const input = record(value)
  const frameNonce =
    typeof input?.frameNonce === "string" ? input.frameNonce.trim() : ""
  if (!frameNonce)
    throw new FigCraftError(
      "figcraft_invalid_result",
      "figcraft.bridge.poll requires frameNonce"
    )
  const conversationId =
    typeof input?.conversationId === "string"
      ? input.conversationId.trim() || undefined
      : undefined
  if (
    JSON.stringify({ frameNonce, conversationId }).length > MAX_POLL_INPUT_BYTES
  ) {
    throw new FigCraftError(
      "figcraft_invalid_result",
      "figcraft.bridge.poll input is too large"
    )
  }
  return { frameNonce, conversationId }
}

function requireResultInput(value: unknown) {
  const input = record(value)
  const frameNonce =
    typeof input?.frameNonce === "string" ? input.frameNonce.trim() : ""
  const requestId =
    typeof input?.requestId === "string" ? input.requestId.trim() : ""
  const result = input?.result
  if (!frameNonce || !requestId || !record(result)) {
    throw new FigCraftError(
      "figcraft_invalid_result",
      "figcraft.bridge.result requires frameNonce, requestId and an MCP result"
    )
  }
  return {
    frameNonce,
    requestId,
    result: result as Parameters<FigCraftBridge["complete"]>[0]["result"],
  }
}

function requireFileInput(value: unknown): {
  conversationId: string
  path?: string
  dataBase64?: string
  fallbackName?: string
} {
  const input = record(value)
  const conversationId =
    typeof input?.conversationId === "string" ? input.conversationId.trim() : ""
  if (!conversationId)
    throw new FigCraftError(
      "figcraft_workspace_error",
      "figcraft workspace file request requires a conversation id"
    )
  const path =
    typeof input?.path === "string" ? input.path.trim() || undefined : undefined
  const dataBase64 =
    typeof input?.dataBase64 === "string" ? input.dataBase64 : undefined
  const fallbackName =
    typeof input?.fallbackName === "string"
      ? input.fallbackName.trim() || "design"
      : "design"
  return { conversationId, path, dataBase64, fallbackName }
}

async function conversationWorkspace(conversationId: string): Promise<string> {
  if (!host)
    throw new FigCraftError(
      "figcraft_workspace_error",
      "FigCraft extension is not active"
    )
  const conversation = await host.conversations.get({ id: conversationId })
  const folder = await host.folders.get({ id: conversation.folderId })
  return folder.path
}

function agentError(error: unknown): Error {
  if (error instanceof FigCraftError) {
    const code =
      error.code === "figcraft_no_frame" || error.code === "figcraft_cancelled"
        ? ErrorCode.Unavailable
        : error.code === "figcraft_busy"
          ? ErrorCode.Conflict
          : error.code === "figcraft_error"
            ? ErrorCode.InternalError
            : ErrorCode.InvalidParams
    return new CodegError(code, `${error.code}: ${error.message}`, {
      figcraftCode: error.code,
    })
  }
  return error instanceof Error ? error : new Error(String(error))
}

export default defineExtension({
  activate(codeg) {
    host = codeg
    bridge = new FigCraftBridge()
    codeg.hooks.on("session.open.before", () => ({
      instructions: [routerInstructions()],
    }))

    codeg.hooks.on("prompt.before", (input) => {
      const domain = classifyDesignPrompt(input.text)
      if (!domain) return
      return {
        append: [
          {
            text: `${designCoreInstructions()}\n\n${domainInstructions(domain)}`,
            visible: false,
          },
        ],
      }
    })

    for (const tool of generatedTools()) {
      codeg.tools.handle(tool.name, async (input, context) => {
        try {
          assertFilePolicy(tool.name, input)
          if (!bridge)
            throw new FigCraftError(
              "figcraft_cancelled",
              "FigCraft extension is not active"
            )
          return await bridge.call(
            tool.name,
            input,
            context.conversationId,
            context.signal
          )
        } catch (error) {
          throw agentError(error)
        }
      })
    }

    codeg.panels.handle(
      "figcraft",
      "figcraft.files.defaultPath",
      async (input) => {
        try {
          const file = requireFileInput(input)
          const workspace = await conversationWorkspace(file.conversationId)
          return {
            path: workspaceDefaultPath(
              workspace,
              file.fallbackName ?? "design"
            ),
          }
        } catch (error) {
          throw agentError(error)
        }
      }
    )

    codeg.panels.handle("figcraft", "figcraft.files.read", async (input) => {
      try {
        const file = requireFileInput(input)
        if (!file.path)
          throw new FigCraftError(
            "figcraft_workspace_error",
            "figcraft.files.read requires a path"
          )
        return await readWorkspaceFile(
          await conversationWorkspace(file.conversationId),
          file.path
        )
      } catch (error) {
        throw agentError(error)
      }
    })

    codeg.panels.handle("figcraft", "figcraft.files.write", async (input) => {
      try {
        const file = requireFileInput(input)
        if (!file.dataBase64)
          throw new FigCraftError(
            "figcraft_workspace_error",
            "figcraft.files.write requires dataBase64"
          )
        return await writeWorkspaceFile(
          await conversationWorkspace(file.conversationId),
          file.path,
          file.dataBase64,
          file.fallbackName ?? "design"
        )
      } catch (error) {
        throw agentError(error)
      }
    })

    codeg.panels.handle(
      "figcraft",
      "figcraft.bridge.poll",
      async (input, context) => {
        try {
          const poll = requirePollInput(input)
          if (!bridge)
            throw new FigCraftError(
              "figcraft_cancelled",
              "FigCraft extension is not active"
            )
          return await bridge.poll(poll, context.signal)
        } catch (error) {
          throw agentError(error)
        }
      }
    )

    codeg.panels.handle("figcraft", "figcraft.bridge.close", async (input) => {
      const value = record(input)
      const frameNonce =
        typeof value?.frameNonce === "string" ? value.frameNonce.trim() : ""
      if (!frameNonce)
        throw agentError(
          new FigCraftError(
            "figcraft_invalid_result",
            "figcraft.bridge.close requires frameNonce"
          )
        )
      bridge?.unregister(frameNonce)
      return { ok: true }
    })

    codeg.panels.handle("figcraft", "figcraft.bridge.result", async (input) => {
      try {
        if (!bridge)
          throw new FigCraftError(
            "figcraft_cancelled",
            "FigCraft extension is not active"
          )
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
    host = undefined
  },
})
