"use client"

/**
 * Auto-continuation for Codex's "stream disconnected before completion"
 * failure. The backend matches the error's text prefix and, when enabled,
 * puts a continuation at the front of the ORIGINAL conversation's queue —
 * it never creates a new session. `max_count` caps consecutive failures and
 * resets after any successful turn.
 */

import { useCallback, useEffect, useState } from "react"
import { useTranslations } from "next-intl"
import { ShieldAlert } from "lucide-react"
import { toast } from "sonner"

import { SettingCard, SettingRow } from "@/components/shared/setting-card"
import {
  SettingsError,
  SettingsSaveBar,
  SettingsSection,
} from "@/components/shared/settings-section"
import { Input } from "@/components/ui/input"
import { Switch } from "@/components/ui/switch"
import {
  getStreamDisconnectSettings,
  updateStreamDisconnectSettings,
} from "@/lib/api"
import { toErrorMessage } from "@/lib/app-error"
import type { StreamDisconnectContinuationSettings } from "@/lib/types"

const MAX_COUNT_MIN = 1
const MAX_COUNT_MAX = 10

export function StreamDisconnectSettingsSection() {
  const t = useTranslations("StreamDisconnectSettings")
  const [settings, setSettings] =
    useState<StreamDisconnectContinuationSettings | null>(null)
  const [saved, setSaved] =
    useState<StreamDisconnectContinuationSettings | null>(null)
  const [loading, setLoading] = useState(true)
  const [saving, setSaving] = useState(false)
  const [loadError, setLoadError] = useState<string | null>(null)

  useEffect(() => {
    let cancelled = false
    getStreamDisconnectSettings()
      .then((result) => {
        if (cancelled) return
        setSettings(result)
        setSaved(result)
      })
      .catch((err) => {
        if (cancelled) return
        setLoadError(toErrorMessage(err))
      })
      .finally(() => {
        if (!cancelled) setLoading(false)
      })
    return () => {
      cancelled = true
    }
  }, [])

  const dirty =
    settings !== null &&
    saved !== null &&
    (settings.enabled !== saved.enabled ||
      settings.max_count !== saved.max_count)

  const save = useCallback(async () => {
    if (!settings) return
    // Clamp at the boundary, not on each keystroke: typing "5" into a cleared
    // field must not be reinterpreted as "15" and capped at 10 mid-entry.
    const desired = {
      ...settings,
      max_count: Math.min(
        MAX_COUNT_MAX,
        Math.max(MAX_COUNT_MIN, settings.max_count || MAX_COUNT_MIN)
      ),
    }
    setSaving(true)
    try {
      const result = await updateStreamDisconnectSettings(desired)
      setSettings(result)
      setSaved(result)
    } catch (err) {
      toast.error(t("saveFailed", { message: toErrorMessage(err) }))
    } finally {
      setSaving(false)
    }
  }, [settings, t])

  // The picker replaces the whole stored value; a guessed default would let
  // the user "confirm" a choice they never made.
  if (!settings) return null

  return (
    <SettingsSection
      icon={ShieldAlert}
      title={t("title")}
      description={t("description")}
    >
      {loadError && <SettingsError>{loadError}</SettingsError>}
      <SettingCard>
        <SettingRow
          icon={ShieldAlert}
          title={t("enable")}
          description={t("enableHint")}
          htmlFor="stream-disconnect-enabled"
          control={
            <Switch
              id="stream-disconnect-enabled"
              checked={settings.enabled}
              onCheckedChange={(enabled) =>
                setSettings((prev) => (prev ? { ...prev, enabled } : prev))
              }
              disabled={loading || saving}
            />
          }
        />
        <SettingRow
          icon={ShieldAlert}
          title={t("maxCount")}
          description={t("maxCountHint", {
            min: MAX_COUNT_MIN,
            max: MAX_COUNT_MAX,
          })}
          htmlFor="stream-disconnect-max-count"
          control={
            <Input
              id="stream-disconnect-max-count"
              type="number"
              min={MAX_COUNT_MIN}
              max={MAX_COUNT_MAX}
              value={settings.max_count}
              onChange={(event) =>
                setSettings((prev) =>
                  prev
                    ? { ...prev, max_count: Number(event.target.value) }
                    : prev
                )
              }
              disabled={loading || saving || !settings.enabled}
              className="h-8 w-24 bg-background text-xs"
            />
          }
        />
      </SettingCard>
      <SettingsSaveBar
        onSave={() => void save()}
        saving={saving}
        disabled={loading || !dirty}
        label={t("save")}
        savingLabel={t("saving")}
      />
    </SettingsSection>
  )
}
