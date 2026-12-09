import { cleanup, render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { NextIntlClientProvider } from "next-intl"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"

import enMessages from "@/i18n/messages/en.json"
import type { RateLimitContinuationSettings } from "@/lib/types"

const getSettings = vi.fn<() => Promise<RateLimitContinuationSettings>>()
const updateSettings =
  vi.fn<
    (
      settings: RateLimitContinuationSettings
    ) => Promise<RateLimitContinuationSettings>
  >()
const toastError = vi.fn()

vi.mock("@/lib/api", () => ({
  getRateLimitSettings: () => getSettings(),
  updateRateLimitSettings: (settings: RateLimitContinuationSettings) =>
    updateSettings(settings),
}))
vi.mock("sonner", () => ({ toast: { error: (m: string) => toastError(m) } }))

import { RateLimitSettingsSection } from "./rate-limit-settings"

function renderSection() {
  return render(
    <NextIntlClientProvider locale="en" messages={enMessages}>
      <RateLimitSettingsSection />
    </NextIntlClientProvider>
  )
}

beforeEach(() => {
  toastError.mockClear()
  getSettings.mockReset()
  updateSettings.mockReset()
  getSettings.mockResolvedValue({ enabled: true, max_count: 10 })
})
afterEach(() => cleanup())

describe("RateLimitSettingsSection", () => {
  it("shows the stored switch and cap", async () => {
    renderSection()
    expect(await screen.findByRole("switch")).toBeChecked()
    expect(await screen.findByLabelText("Max consecutive retries")).toHaveValue(
      10
    )
  })

  it("persists a new cap", async () => {
    const user = userEvent.setup()
    updateSettings.mockImplementation(async (settings) => settings)
    renderSection()

    const input = await screen.findByLabelText("Max consecutive retries")
    await user.clear(input)
    await user.type(input, "25")
    await user.click(screen.getByRole("button", { name: "Save" }))

    await waitFor(() =>
      expect(updateSettings).toHaveBeenCalledWith({
        enabled: true,
        max_count: 25,
      })
    )
  })

  it("clamps the cap to the configured maximum", async () => {
    const user = userEvent.setup()
    updateSettings.mockImplementation(async (settings) => settings)
    renderSection()

    const input = await screen.findByLabelText("Max consecutive retries")
    await user.clear(input)
    await user.type(input, "99")
    await user.click(screen.getByRole("button", { name: "Save" }))

    await waitFor(() =>
      expect(updateSettings).toHaveBeenCalledWith({
        enabled: true,
        max_count: 50,
      })
    )
  })

  it("turns auto-continue off and saves", async () => {
    const user = userEvent.setup()
    updateSettings.mockImplementation(async (settings) => settings)
    renderSection()

    await user.click(await screen.findByRole("switch"))
    await user.click(screen.getByRole("button", { name: "Save" }))

    await waitFor(() =>
      expect(updateSettings).toHaveBeenCalledWith({
        enabled: false,
        max_count: 10,
      })
    )
  })

  it("reports a failed write", async () => {
    const user = userEvent.setup()
    updateSettings.mockRejectedValue(new Error("db locked"))
    renderSection()

    await user.click(await screen.findByRole("switch"))
    await user.click(screen.getByRole("button", { name: "Save" }))

    await waitFor(() => expect(toastError).toHaveBeenCalled())
  })
})
