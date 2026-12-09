import { RateLimitSettingsSection } from "@/components/settings/rate-limit-settings"
import { StreamDisconnectSettingsSection } from "@/components/settings/stream-disconnect-settings"
import { TurnLimitContinuationSettingsSection } from "@/components/settings/turn-limit-continuation-settings"

export default function SettingsErrorHandlingPage() {
  return (
    <div className="flex flex-col gap-6">
      <TurnLimitContinuationSettingsSection />
      <StreamDisconnectSettingsSection />
      <RateLimitSettingsSection />
    </div>
  )
}
