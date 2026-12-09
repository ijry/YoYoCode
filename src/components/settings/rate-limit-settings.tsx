"use client"

/**
 * Auto-continuation for a generic upstream "rate limit exceeded" failure.
 * The backend matches the error's text or its error code and, when enabled,
 * puts a continuation at the front of the ORIGINAL conversation's queue — a
 * rate limit can only be waited out, so no new session is created.
 * `max_count` caps consecutive failures and resets after any successful turn.
 */

import { useCallback, useEffect, useState } from "react"
import { useTranslations } from "next-intl"
import { Gauge } from "lucide-react"
import { toast } from "sonner"

import { SettingCard, SettingRow } from "@/components/shared/setting-card"
import {
  SettingsError,
  SettingsSaveBar,
  SettingsSection,
} from "@/components/shared/settings-section"
import { Input } from "@/components/ui/input"
import { Switch } from "@/components/ui/switch"
import { getRateLimitSettings, updateRateLimitSettings } from "@/lib/api"
import { toErrorMessage } from "@/lib/app-error"
import type { RateLimitContinuationSettings } from "@/lib/types"

const MAX_COUNT_MIN = 1
const MAX_COUNT_MAX = 50

export function RateLimitSettingsSection() {
  const t = useTranslations("RateLimitSettings")
  const [settings, setSettings] =
    useState<RateLimitContinuationSettings | null>(null)
  const [saved, setSaved] = useState<RateLimitContinuationSettings | null>(null)
  const [loading, setLoading] = useState(true)
  const [saving, setSaving] = useState(false)
  const [loadError, setLoadError] = useState<string | null>(null)

  useEffect(() => {
    let cancelled = false
    getRateLimitSettings()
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
    // field must not be reinterpreted as "15" and capped mid-entry.
    const desired = {
      ...settings,
      max_count: Math.min(
        MAX_COUNT_MAX,
        Math.max(MAX_COUNT_MIN, settings.max_count || MAX_COUNT_MIN)
      ),
    }
    setSaving(true)
    try {
      const result = await updateRateLimitSettings(desired)
      setSettings(result)
      setSaved(result)
    } catch (err) {
      toast.error(t("saveFailed", { message: toErrorMessage(err) }))
    } finally {
      setSaving(false)
    }
  }, [settings, t])

  // The setting replaces the whole stored value; a guessed default would let
  // the user "confirm" a choice they never made.
  if (!settings) return null

  return (
    <SettingsSection
      icon={Gauge}
      title={t("title")}
      description={t("description")}
    >
      {loadError && <SettingsError>{loadError}</SettingsError>}
      <SettingCard>
        <SettingRow
          icon={Gauge}
          title={t("enable")}
          description={t("enableHint")}
          htmlFor="rate-limit-enabled"
          control={
            <Switch
              id="rate-limit-enabled"
              checked={settings.enabled}
              onCheckedChange={(enabled) =>
                setSettings((prev) => (prev ? { ...prev, enabled } : prev))
              }
              disabled={loading || saving}
            />
          }
        />
        <SettingRow
          icon={Gauge}
          title={t("maxCount")}
          description={t("maxCountHint", {
            min: MAX_COUNT_MIN,
            max: MAX_COUNT_MAX,
          })}
          htmlFor="rate-limit-max-count"
          control={
            <Input
              id="rate-limit-max-count"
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
