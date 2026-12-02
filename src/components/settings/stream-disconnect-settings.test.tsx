import { cleanup, render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { NextIntlClientProvider } from "next-intl"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"

import enMessages from "@/i18n/messages/en.json"
import type { StreamDisconnectContinuationSettings } from "@/lib/types"

const getSettings = vi.fn<() => Promise<StreamDisconnectContinuationSettings>>()
const updateSettings =
  vi.fn<
    (
      settings: StreamDisconnectContinuationSettings
    ) => Promise<StreamDisconnectContinuationSettings>
  >()
const toastError = vi.fn()

vi.mock("@/lib/api", () => ({
  getStreamDisconnectSettings: () => getSettings(),
  updateStreamDisconnectSettings: (
    settings: StreamDisconnectContinuationSettings
  ) => updateSettings(settings),
}))
vi.mock("sonner", () => ({ toast: { error: (m: string) => toastError(m) } }))

import { StreamDisconnectSettingsSection } from "./stream-disconnect-settings"

function renderSection() {
  return render(
    <NextIntlClientProvider locale="en" messages={enMessages}>
      <StreamDisconnectSettingsSection />
    </NextIntlClientProvider>
  )
}

beforeEach(() => {
  toastError.mockClear()
  getSettings.mockReset()
  updateSettings.mockReset()
  getSettings.mockResolvedValue({ enabled: true, max_count: 3 })
})
afterEach(() => cleanup())

describe("StreamDisconnectSettingsSection", () => {
  it("shows the stored switch and cap", async () => {
    renderSection()
    expect(await screen.findByRole("switch")).toBeChecked()
    expect(await screen.findByLabelText("Max consecutive retries")).toHaveValue(
      3
    )
  })

  it("persists a new cap", async () => {
    const user = userEvent.setup()
    updateSettings.mockImplementation(async (settings) => settings)
    renderSection()

    const input = await screen.findByLabelText("Max consecutive retries")
    await user.clear(input)
    await user.type(input, "5")
    await user.click(screen.getByRole("button", { name: "Save" }))

    await waitFor(() =>
      expect(updateSettings).toHaveBeenCalledWith({
        enabled: true,
        max_count: 5,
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
        max_count: 3,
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
