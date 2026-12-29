"use client"

import { useCallback, useEffect, useRef, useState } from "react"
import type { PromptDraft, PromptHandle } from "@/lib/types"
import type {
  MessageQueueChangedPayload,
  PersistedQueueItem,
  MessageQueueSaveItem,
  MessageQueueState,
} from "@/lib/types"
import { randomUUID } from "@/lib/utils"
import {
  messageQueueList,
  messageQueueSave,
  messageQueueRetry,
  messageQueueState,
  messageQueueContinue,
  messageQueueReleaseHold,
  messageQueuePause,
  messageQueueSetPaused,
  messageQueueSendNow,
  messageQueueEnqueue,
  messageQueueSetSchedule,
  messageQueueRemove,
} from "@/lib/api"
import { getTransport } from "@/lib/transport"
import { readMessageQueueCapabilities } from "@/lib/message-queue-capabilities"
import {
  subscribe,
  onTransportReconnect,
  onTransportReady,
} from "@/lib/platform"

export const MESSAGE_QUEUE_CHANGED_EVENT = "message-queue://changed"

export interface QueuedMessage {
  id: string
  draft: PromptDraft
  /**
   * The mode this message will be sent under. `null` means "leave the agent's
   * mode alone" — an explicit choice for the answer / plan-notes retry paths,
   * which must not switch mode on their way out.
   *
   * That is why {@link QueuedMessage.adoptSendTimeMode} exists as a separate
   * flag rather than being spelled `modeId === null`: "unknown yet" and
   * "deliberately none" are different intents.
   */
  modeId: string | null
  /**
   * Resolve the mode when this message actually SENDS, ignoring `modeId`.
   *
   * For messages queued before their tab could know its modes — a prompt parked
   * on a brand-new draft by "ask about this selection", which is enqueued while
   * the connection is still coming up. Without it the agent would run in
   * whatever mode it happened to start in while the composer above displayed the
   * user's saved mode.
   */
  adoptSendTimeMode?: boolean
  deliveryState?: PersistedQueueItem["delivery_state"]
  lastError?: string | null
  /** RFC 3339 one-off schedule instant; absent = ordinary send-later. */
  scheduledAt?: string | null
  persistedDraftJson?: string
  /**
   * A prompt the backend holds for this row (plan §7.3): an extension already
   * admitted it, and it was rerouted instead of consumed. The row shows the
   * approved display copy (`draft`) and sends this handle in its place, so
   * the hooks do not run on it twice. Absent on every other row.
   */
  promptHandle?: PromptHandle
}

/** Options for a queued row. */
export interface QueueItemOptions {
  adoptSendTimeMode?: boolean
  /** See {@link QueuedMessage.promptHandle}. */
  promptHandle?: PromptHandle | null
}

/** `item` without its held prompt: an edit makes it new content. */
function withoutPromptHandle(item: QueuedMessage): QueuedMessage {
  if (item.promptHandle === undefined) return item
  const next = { ...item }
  delete next.promptHandle
  return next
}

export interface UseMessageQueueReturn {
  queue: QueuedMessage[]
  /** null while checking the host (fail closed), true = Rust owns drain. */
  backendDrain: boolean | null
  /** True only when the host accepts the atomic schedule/enqueue/remove APIs. */
  scheduledSend: boolean
  /** True when the host persists an explicit automatic-send pause. */
  manualQueuePause: boolean
  itemPause: boolean
  pauseItem: (id: string, paused: boolean) => Promise<void>
  control: MessageQueueState | null
  continueTask: () => Promise<void>
  /** Persist a manual pause until the user explicitly releases it. */
  pauseQueue: () => Promise<void>
  /** Lift a user-stop or manual-pause hold so the queue can drain again. */
  releaseHold: () => Promise<void>
  /** Send ONE queued row immediately at the user's request (held-queue override). */
  sendNow: (id: string) => Promise<void>
  enqueue: (
    draft: PromptDraft,
    modeId: string | null,
    opts?: QueueItemOptions
  ) => void
  /**
   * Append a message with a one-off schedule time through the host's atomic
   * enqueue. Rejects when the host does not declare `scheduled_send`; callers
   * keep the draft on failure.
   */
  enqueueScheduled: (
    draft: PromptDraft,
    modeId: string | null,
    scheduledAt: string
  ) => Promise<void>
  /**
   * Move one pending item between ordinary (`null`) and scheduled, keeping
   * its id, body and mode. Rejects on non-capable hosts or non-pending items.
   */
  scheduleItem: (id: string, scheduledAt: string | null) => Promise<void>
  /**
   * Explicit delete through the host API (tombstoned server-side, so a stale
   * full save cannot resurrect it); falls back to the legacy full save on
   * older hosts.
   */
  removeItem: (id: string) => Promise<void>
  /**
   * Put a draft back at the FRONT of the queue. Used when an auto-flushed item
   * was dequeued, sent, and bounced (TurnBusyError): it must return to the head
   * so it retries before items that were already behind it (FIFO preserved).
   * A bounced held prompt comes back with its handle.
   */
  requeueFront: (
    draft: PromptDraft,
    modeId: string | null,
    opts?: { promptHandle?: PromptHandle | null }
  ) => void
  dequeue: () => QueuedMessage | undefined
  remove: (id: string) => void
  reorder: (items: QueuedMessage[]) => void
  /** Prioritize a still-queued item using its latest draft and mode. */
  moveToFront: (id: string) => void
  /** Save an edit of a row. An edit drops the row's held prompt: what the
   *  user changed is sent, and admitted, afresh. A row that went out while its
   *  edit waited for a dictated text comes back with the edit: the correction
   *  is not lost with it. */
  updateItem: (id: string, draft: PromptDraft) => void
  /** Turn a still-queued row into a held prompt (a queued steer the backend
   *  admitted and rerouted): it shows `draft`, the display copy, and sends
   *  `promptHandle`. Only while the row still holds `sentDraft`, the draft
   *  that was steered: a row edited meanwhile keeps the edit. Leaves editing
   *  alone. */
  holdItem: (
    id: string,
    draft: PromptDraft,
    promptHandle: PromptHandle,
    sentDraft: PromptDraft
  ) => void
  /**
   * The queue length, read SYNCHRONOUSLY from the authoritative ref — it
   * reflects the same-tick result of an enqueue/requeue/dequeue, before React
   * commits the next render. Callers gating on "is the queue non-empty right
   * now" — the direct-send routing — must use this rather than `queue.length`
   * (which lags a render).
   */
  getQueueLength: () => number
  editingItemId: string | null
  startEditing: (id: string) => void
  cancelEditing: () => void
  retryItem: (id: string) => Promise<void>
}

function serializeDraft(
  draft: PromptDraft,
  promptHandle?: PromptHandle
): string {
  return JSON.stringify({
    ...draft,
    ...(promptHandle ? { promptHandle } : {}),
  })
}

function parseItem(item: PersistedQueueItem): QueuedMessage | null {
  try {
    const { promptHandle, ...draft } = JSON.parse(
      item.draft_json
    ) as PromptDraft & {
      promptHandle?: PromptHandle
    }
    if (
      typeof draft.displayText !== "string" ||
      !Array.isArray(draft.blocks) ||
      (promptHandle !== undefined &&
        (typeof promptHandle !== "string" || !promptHandle))
    ) {
      throw new Error("Invalid persisted prompt draft")
    }
    return {
      id: item.id,
      draft,
      ...(promptHandle ? { promptHandle } : {}),
      modeId: item.mode_id,
      adoptSendTimeMode: item.adopt_send_time_mode || undefined,
      ...(item.delivery_state ? { deliveryState: item.delivery_state } : {}),
      ...(item.last_error ? { lastError: item.last_error } : {}),
      ...(item.scheduled_at ? { scheduledAt: item.scheduled_at } : {}),
    }
  } catch {
    if (item.delivery_state !== "failed" && item.delivery_state !== "uncertain")
      return null
    return {
      id: item.id,
      draft: { blocks: [], displayText: item.id },
      modeId: item.mode_id,
      deliveryState: item.delivery_state,
      lastError: item.last_error,
      persistedDraftJson: item.draft_json,
    }
  }
}

function toSaveItem(q: QueuedMessage): MessageQueueSaveItem {
  return {
    id: q.id,
    draftJson: q.persistedDraftJson ?? serializeDraft(q.draft, q.promptHandle),
    modeId: q.modeId,
    adoptSendTimeMode: q.adoptSendTimeMode ?? false,
  }
}

/**
 * Manages a conversation's "send later" message queue.
 *
 * Without an `ownerId` (e.g. an unbound draft tab) the queue is purely in-memory
 * and behaves exactly as before — synchronous, no persistence, no network. This
 * keeps the existing unit tests (which construct the hook with no owner) valid.
 *
 * With an `ownerId` (a conversation id) the queue is PERSISTED to the backend and
 * SYNCHRONIZED across every window / web client:
 *  - on mount (and whenever the owner changes) the persisted queue is loaded;
 *  - every local mutation is persisted via `message_queue_save`;
 *  - a `message-queue://changed` broadcast (emitted by the backend on every save)
 *    lets other clients converge to the same queue. The originating client
 *    ignores its own echo via the `origin` tag so a concurrent local mutation is
 *    never clobbered by the broadcast it triggered.
 */
export function useMessageQueue(
  ownerId?: string | null
): UseMessageQueueReturn {
  const [queue, setQueue] = useState<QueuedMessage[]>([])
  const [control, setControl] = useState<MessageQueueState | null>(null)
  const controlRef = useRef<MessageQueueState | null>(null)
  const [backendDrain, setBackendDrain] = useState<boolean | null>(
    ownerId ? null : false
  )
  const backendDrainRef = useRef<boolean | null>(ownerId ? null : false)
  const [scheduledSend, setScheduledSend] = useState(false)
  const scheduledSendRef = useRef(false)
  const [itemPause, setItemPause] = useState(false)
  const itemPauseRef = useRef(false)
  const [manualQueuePause, setManualQueuePause] = useState(false)
  const manualQueuePauseRef = useRef(false)
  const queueRevision = useRef(0)
  const persistChain = useRef<Promise<void>>(Promise.resolve())
  const [editingItemId, setEditingItemId] = useState<string | null>(null)
  /** The row being edited as it was: it may go out before the edit is saved. */
  const editedRef = useRef<QueuedMessage | undefined>(undefined)
  // Authoritative copy of the queue, updated SYNCHRONOUSLY by every mutation
  // (before the React state commit). Reads that must observe the same-tick
  // result of a mutation — the direct-send queue routing — go through this
  // ref / `getQueueLength`, NOT the `queue` state (which lags until React
  // commits) and NOT a passive-effect-synced mirror (which lags a full
  // render). Without this, a bounce that re-queues a draft leaves a window
  // where a caller still sees an empty queue.
  const queueRef = useRef<QueuedMessage[]>(queue)

  // Latest owner / client id, read inside async callbacks without re-subscribing.
  // Synced in effects, not during render: the react-hooks lint bans ref writes
  // in render. Discrete events flush passive effects first, so a handler can
  // never observe a stale owner; a broadcast racing that flush window fails its
  // owner check and is healed by the load effect below.
  const ownerIdRef = useRef<string | null | undefined>(ownerId)
  useEffect(() => {
    ownerIdRef.current = ownerId
  }, [ownerId])
  const clientIdRef = useRef<string>(randomUUID())
  const editingItemIdRef = useRef<string | null>(null)
  useEffect(() => {
    editingItemIdRef.current = editingItemId
  }, [editingItemId])
  // Tracks the previously-bound owner so we can tell "bind" from "switch".
  const prevOwnerRef = useRef<string | null | undefined>(undefined)
  const ownerHydratedRef = useRef(false)

  // Persist the current queue to the backend (if owned) and broadcast.
  const persist = useCallback((next: QueuedMessage[]) => {
    const owner = ownerIdRef.current
    if (!owner || !ownerHydratedRef.current) return
    const items = next.map(toSaveItem)
    const revision = queueRevision.current
    // Reload the host after a save, but never overwrite a later local mutation
    // or a newer drain broadcast with an earlier request's result.
    persistChain.current = persistChain.current
      .then(() => messageQueueSave(owner, items, clientIdRef.current))
      .then(() => messageQueueList(owner))
      .then((items) => {
        if (ownerIdRef.current !== owner || queueRevision.current !== revision)
          return
        const parsed = items
          .map(parseItem)
          .filter((item): item is QueuedMessage => item !== null)
        queueRef.current = parsed
        queueRevision.current += 1
        setQueue(parsed)
      })
      .catch(() => {})
  }, [])

  // Update the authoritative ref first, then schedule the render. A plain value
  // (not a functional updater) is correct because `queueRef.current` is always
  // the latest committed value.
  const commit = useCallback((next: QueuedMessage[]) => {
    queueRef.current = next
    queueRevision.current += 1
    setQueue(next)
  }, [])

  // Adopt an authoritative server list (API returns / hydrations), keeping
  // any not-yet-hydrated parked drafts at the tail. A parked merge persists
  // so the host learns the draft the server list could not include.
  const adoptServerItems = useCallback(
    (items: PersistedQueueItem[]) => {
      const parsed = items
        .map(parseItem)
        .filter((item): item is QueuedMessage => item !== null)
      const parked = ownerHydratedRef.current ? [] : queueRef.current
      const ids = new Set(parsed.map((item) => item.id))
      const merged = [...parsed, ...parked.filter((item) => !ids.has(item.id))]
      queueRef.current = merged
      ownerHydratedRef.current = true
      queueRevision.current += 1
      setQueue(merged)
      if (parked.length > 0) persist(merged)
    },
    [persist]
  )

  // Host capability is independent of a live ACP connection. An unresolved
  // or offline probe never enables legacy dequeue on an owned queue.
  useEffect(() => {
    let cancelled = false
    const check = async (refresh = false) => {
      if (!ownerId) {
        backendDrainRef.current = false
        setBackendDrain(false)
        scheduledSendRef.current = false
        setScheduledSend(false)
        itemPauseRef.current = false
        setItemPause(false)
        manualQueuePauseRef.current = false
        setManualQueuePause(false)
        return
      }
      backendDrainRef.current = null
      setBackendDrain(null)
      // A different/offline host must re-confirm support before this control
      // can act. Do not carry a previous host's capability into the new probe.
      itemPauseRef.current = false
      setItemPause(false)
      manualQueuePauseRef.current = false
      setManualQueuePause(false)
      try {
        const capabilities = await readMessageQueueCapabilities(getTransport())
        if (cancelled) return
        backendDrainRef.current = capabilities.backend_drain
        setBackendDrain(capabilities.backend_drain)
        const canSchedule =
          capabilities.backend_drain && capabilities.scheduled_send === true
        scheduledSendRef.current = canSchedule
        setScheduledSend(canSchedule)
        const canPauseItem =
          capabilities.backend_drain && capabilities.item_pause === true
        itemPauseRef.current = canPauseItem
        setItemPause(canPauseItem)
        const canPause =
          capabilities.backend_drain && capabilities.manual_queue_pause === true
        manualQueuePauseRef.current = canPause
        setManualQueuePause(canPause)
        if (capabilities.pause_recovery) {
          const next = await messageQueueState(ownerId)
          if (
            !cancelled &&
            next.revision >= (controlRef.current?.revision ?? -1)
          ) {
            controlRef.current = next
            setControl(next)
          }
        }
        if (!ownerHydratedRef.current && !refresh) return
        const revision = queueRevision.current
        const parked = ownerHydratedRef.current ? [] : queueRef.current
        const items = await messageQueueList(ownerId)
        if (cancelled || queueRevision.current !== revision) return
        const parsed = items
          .map(parseItem)
          .filter((item): item is QueuedMessage => item !== null)
        const ids = new Set(parsed.map((item) => item.id))
        const merged = [
          ...parsed,
          ...parked.filter((item) => !ids.has(item.id)),
        ]
        queueRef.current = merged
        ownerHydratedRef.current = true
        queueRevision.current += 1
        setQueue(merged)
        if (parked.length > 0) persist(merged)
      } catch {
        // onReady/onReconnect retry when the actual host can answer.
      }
    }
    void check()
    const unsubscribeReady = ownerId
      ? onTransportReady(() => void check(true))
      : null
    const unsubscribeReconnect = ownerId
      ? onTransportReconnect(() => void check(true))
      : null
    return () => {
      cancelled = true
      unsubscribeReady?.()
      unsubscribeReconnect?.()
    }
  }, [ownerId, persist])

  // Load the persisted queue when the owner appears or changes.
  useEffect(() => {
    if (!ownerId) {
      prevOwnerRef.current = ownerId
      return
    }
    const prev = prevOwnerRef.current
    prevOwnerRef.current = ownerId
    // Clear the old owner's authoritative queue before starting the new read;
    // otherwise parked-draft hydration can persist it into the wrong session.
    if (prev && prev !== ownerId) commit([])
    ownerHydratedRef.current = false
    let cancelled = false
    const revision = queueRevision.current
    messageQueueList(ownerId)
      .then((items) => {
        if (
          cancelled ||
          (ownerHydratedRef.current && queueRevision.current !== revision)
        )
          return
        const parked = ownerHydratedRef.current ? [] : queueRef.current
        ownerHydratedRef.current = true
        const parsed = items
          .map(parseItem)
          .filter((x): x is QueuedMessage => x !== null)
        if (parked.length > 0) {
          const ids = new Set(parsed.map((item) => item.id))
          const merged = [
            ...parsed,
            ...parked.filter((item) => !ids.has(item.id)),
          ]
          commit(merged)
          persist(merged)
        } else {
          commit(parsed)
        }
      })
      .catch(() => {})
    return () => {
      cancelled = true
    }
  }, [ownerId, commit, persist])

  useEffect(() => {
    if (!ownerId) return
    controlRef.current = null
    // Recovery ids and revisions belong to one owner. Drop the previous state
    // while loading so another session cannot reuse its continue/hold controls.
    // eslint-disable-next-line react-hooks/set-state-in-effect
    setControl(null)
    let cancelled = false
    let unsubscribe: (() => void) | undefined
    void subscribe<MessageQueueState>("message-queue://state", (next) => {
      if (
        next.owner_id !== ownerId ||
        next.revision < (controlRef.current?.revision ?? -1)
      )
        return
      controlRef.current = next
      setControl(next)
    }).then((fn) => {
      if (cancelled) fn()
      else unsubscribe = fn
    })
    return () => {
      cancelled = true
      unsubscribe?.()
    }
  }, [ownerId])

  // Cross-client sync: apply broadcasts that originated elsewhere.
  useEffect(() => {
    if (!ownerId) return
    let unsub: (() => void) | undefined
    let cancelled = false
    subscribe<MessageQueueChangedPayload>(
      MESSAGE_QUEUE_CHANGED_EVENT,
      (payload) => {
        if (payload.owner_id !== ownerIdRef.current) return
        if (payload.origin === clientIdRef.current) return
        const parked = ownerHydratedRef.current ? [] : queueRef.current
        ownerHydratedRef.current = true
        const parsed = payload.items
          .map(parseItem)
          .filter((x): x is QueuedMessage => x !== null)
        // If the item being edited vanished on another client, drop edit mode.
        if (
          editingItemIdRef.current !== null &&
          !parsed.some((p) => p.id === editingItemIdRef.current)
        ) {
          setEditingItemId(null)
        }
        const ids = new Set(parsed.map((item) => item.id))
        const merged = [
          ...parsed,
          ...parked.filter((item) => !ids.has(item.id)),
        ]
        commit(merged)
        if (parked.length > 0) persist(merged)
      }
    )
      .then((u) => {
        if (!cancelled) unsub = u
      })
      .catch(() => {})
    return () => {
      cancelled = true
      unsub?.()
    }
  }, [ownerId, commit, persist])

  const enqueue = useCallback(
    (draft: PromptDraft, modeId: string | null, opts?: QueueItemOptions) => {
      const next = [
        ...queueRef.current,
        {
          id: randomUUID(),
          draft,
          modeId,
          ...(opts?.adoptSendTimeMode ? { adoptSendTimeMode: true } : {}),
          ...(opts?.promptHandle ? { promptHandle: opts.promptHandle } : {}),
        },
      ]
      commit(next)
      persist(next)
    },
    [commit, persist]
  )

  const requeueFront = useCallback(
    (
      draft: PromptDraft,
      modeId: string | null,
      opts?: { promptHandle?: PromptHandle | null }
    ) => {
      const next = [
        {
          id: randomUUID(),
          draft,
          modeId,
          ...(opts?.promptHandle ? { promptHandle: opts.promptHandle } : {}),
        },
        ...queueRef.current,
      ]
      commit(next)
      persist(next)
    },
    [commit, persist]
  )

  const dequeue = useCallback((): QueuedMessage | undefined => {
    if (ownerIdRef.current && backendDrainRef.current !== false)
      return undefined
    const current = queueRef.current
    if (current.length === 0) return undefined
    const next = current.slice(1)
    commit(next)
    persist(next)
    return current[0]
  }, [commit, persist])

  const remove = useCallback(
    (id: string) => {
      if (editingItemIdRef.current === id) {
        setEditingItemId(null)
      }
      const next = queueRef.current.filter((item) => item.id !== id)
      commit(next)
      persist(next)
    },
    [commit, persist]
  )

  const reorder = useCallback(
    (items: QueuedMessage[]) => {
      // Apply a reorder ONLY if it is a true permutation of the live queue, and
      // rebuild it from the AUTHORITATIVE items rather than the caller's
      // (possibly stale) objects. A drag emission carries the queue order from
      // the render it began in; if the live queue changed since (dequeue /
      // requeue / remove / updateItem), the dragged array is stale. Reject any
      // length mismatch, unknown id, or repeated id (e.g. `[A, A]` would
      // otherwise drop `B` and duplicate `A`); commit the current item objects
      // in the requested order so a concurrent `updateItem` isn't clobbered.
      const current = queueRef.current
      if (items.length !== current.length) return
      const byId = new Map(current.map((item) => [item.id, item]))
      const seen = new Set<string>()
      const next: QueuedMessage[] = []
      for (const item of items) {
        const authoritative = byId.get(item.id)
        if (!authoritative || seen.has(item.id)) return
        seen.add(item.id)
        next.push(authoritative)
      }
      commit(next)
      persist(next)
    },
    [commit, persist]
  )

  const updateItem = useCallback(
    (id: string, draft: PromptDraft) => {
      const current = queueRef.current
      const gone = !current.some((item) => item.id === id)
      const rows =
        gone && editedRef.current?.id === id
          ? [...current, editedRef.current]
          : current
      const next = rows.map((item) =>
        item.id === id
          ? withoutPromptHandle({
              ...item,
              draft,
              persistedDraftJson: undefined,
            })
          : item
      )
      commit(next)
      persist(next)
      setEditingItemId(null)
    },
    [commit, persist]
  )

  const holdItem = useCallback(
    (
      id: string,
      draft: PromptDraft,
      promptHandle: PromptHandle,
      sentDraft: PromptDraft
    ) => {
      const current = queueRef.current
      const target = current.find((item) => item.id === id)
      if (!target || target.draft !== sentDraft) return
      const next = current.map((item) =>
        item.id === id
          ? { ...item, draft, promptHandle, persistedDraftJson: undefined }
          : item
      )
      commit(next)
      persist(next)
    },
    [commit, persist]
  )

  const moveToFront = useCallback(
    (id: string) => {
      const current = queueRef.current
      const index = current.findIndex((item) => item.id === id)
      if (index <= 0) return
      const next = [current[index], ...current.filter((item) => item.id !== id)]
      commit(next)
      persist(next)
    },
    [commit, persist]
  )

  const getQueueLength = useCallback(() => queueRef.current.length, [])

  const startEditing = useCallback((id: string) => {
    editedRef.current = queueRef.current.find((item) => item.id === id)
    setEditingItemId(id)
  }, [])

  const cancelEditing = useCallback(() => {
    setEditingItemId(null)
  }, [])

  const retryItem = useCallback(
    async (id: string) => {
      const owner = ownerIdRef.current
      if (!owner) return
      const revision = queueRevision.current
      await messageQueueRetry(owner, id)
      const items = await messageQueueList(owner)
      if (ownerIdRef.current !== owner || revision !== queueRevision.current)
        return
      commit(
        items
          .map(parseItem)
          .filter((item): item is QueuedMessage => item !== null)
      )
    },
    [commit]
  )

  const continueTask = useCallback(async () => {
    const owner = ownerIdRef.current
    const failed = controlRef.current?.failed_attempt_id
    if (!owner || !failed || controlRef.current?.status !== "paused") return
    await messageQueueContinue(owner, failed)
    const next = await messageQueueState(owner)
    if (
      ownerIdRef.current === owner &&
      next.revision >= (controlRef.current?.revision ?? -1)
    ) {
      controlRef.current = next
      setControl(next)
    }
  }, [])

  // Pause automatic delivery until the user explicitly releases the hold.
  // The backend owns the state, so refresh it after the command just like the
  // existing release path.
  const pauseQueue = useCallback(async () => {
    const owner = ownerIdRef.current
    if (!owner || !manualQueuePauseRef.current) return
    await messageQueuePause(owner)
    const next = await messageQueueState(owner)
    if (
      ownerIdRef.current === owner &&
      next.revision >= (controlRef.current?.revision ?? -1)
    ) {
      controlRef.current = next
      setControl(next)
    }
  }, [])

  // Both held-queue overrides follow the same shape as `continueTask`: fire
  // the backend action, then re-read the barrier state once so the banner and
  // the send buttons reflect the new revision without waiting for a sweep.
  const releaseHold = useCallback(async () => {
    const owner = ownerIdRef.current
    if (!owner || controlRef.current?.hold == null) return
    await messageQueueReleaseHold(owner)
    const next = await messageQueueState(owner)
    if (
      ownerIdRef.current === owner &&
      next.revision >= (controlRef.current?.revision ?? -1)
    ) {
      controlRef.current = next
      setControl(next)
    }
  }, [])

  const sendNow = useCallback(
    async (id: string) => {
      const owner = ownerIdRef.current
      if (!owner) return
      await messageQueueSendNow(owner, id)
      const [items, next] = await Promise.all([
        messageQueueList(owner),
        messageQueueState(owner),
      ])
      if (ownerIdRef.current !== owner) return
      adoptServerItems(items)
      if (next.revision >= (controlRef.current?.revision ?? -1)) {
        controlRef.current = next
        setControl(next)
      }
    },
    [adoptServerItems]
  )

  const requireScheduleCapability = useCallback(() => {
    const owner = ownerIdRef.current
    if (!owner || !scheduledSendRef.current) {
      throw new Error("scheduled send is not available on this host")
    }
    return owner
  }, [])

  const enqueueScheduled = useCallback(
    async (draft: PromptDraft, modeId: string | null, scheduledAt: string) => {
      const owner = requireScheduleCapability()
      const revision = queueRevision.current
      const items = await messageQueueEnqueue(
        owner,
        {
          id: randomUUID(),
          draftJson: serializeDraft(draft),
          modeId,
          adoptSendTimeMode: false,
        },
        scheduledAt,
        clientIdRef.current
      )
      if (ownerIdRef.current !== owner || revision !== queueRevision.current)
        return
      adoptServerItems(items)
    },
    [adoptServerItems, requireScheduleCapability]
  )

  const scheduleItem = useCallback(
    async (id: string, scheduledAt: string | null) => {
      const owner = requireScheduleCapability()
      const revision = queueRevision.current
      const items = await messageQueueSetSchedule(owner, id, scheduledAt)
      if (ownerIdRef.current !== owner || revision !== queueRevision.current)
        return
      adoptServerItems(items)
    },
    [adoptServerItems, requireScheduleCapability]
  )

  const pauseItem = useCallback(
    async (id: string, paused: boolean) => {
      const owner = ownerIdRef.current
      if (!owner || !itemPauseRef.current) {
        throw new Error("message pause is not available on this host")
      }
      const revision = queueRevision.current
      const items = await messageQueueSetPaused(owner, id, paused)
      if (ownerIdRef.current !== owner || revision !== queueRevision.current)
        return
      adoptServerItems(items)
    },
    [adoptServerItems]
  )

  const removeItem = useCallback(
    async (id: string) => {
      if (!scheduledSendRef.current) {
        remove(id)
        return
      }
      const owner = requireScheduleCapability()
      const revision = queueRevision.current
      const items = await messageQueueRemove(owner, id)
      if (ownerIdRef.current !== owner || revision !== queueRevision.current)
        return
      adoptServerItems(items)
    },
    [remove, requireScheduleCapability, adoptServerItems]
  )

  return {
    queue,
    control,
    continueTask,
    pauseQueue,
    releaseHold,
    sendNow,
    backendDrain,
    scheduledSend,
    manualQueuePause,
    itemPause,
    pauseItem,
    enqueue,
    enqueueScheduled,
    scheduleItem,
    removeItem,
    requeueFront,
    dequeue,
    remove,
    reorder,
    moveToFront,
    updateItem,
    holdItem,
    getQueueLength,
    editingItemId,
    startEditing,
    cancelEditing,
    retryItem,
  }
}
