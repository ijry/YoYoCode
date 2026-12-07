import { act, cleanup, render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { NextIntlClientProvider } from "next-intl"
import { OverlayScrollbars } from "overlayscrollbars"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"

import enMessages from "@/i18n/messages/en.json"
import { leafIds } from "@/lib/tab-group-layout"
import type { FolderDetail } from "@/lib/types"
import {
  resetAppWorkspaceStore,
  useAppWorkspaceStore,
} from "@/stores/app-workspace-store"
import {
  resetFolderTabsStore,
  useFolderTabsStore,
} from "@/stores/folder-tabs-store"
import { resetTabStore, useTabStore } from "@/stores/tab-store"

// Keep the menu, motion, tab store, and scrollbar implementation real. Only
// services and unrelated workspace chrome are replaced in this integration test.
vi.mock("@/lib/api", () => ({
  listOpenedTabs: vi.fn(),
  saveOpenedTabs: vi.fn(),
  getFolderConversation: vi.fn(),
}))
vi.mock("@/lib/platform", () => ({
  subscribe: vi.fn(),
  onTransportReconnect: vi.fn(),
}))
vi.mock("@/contexts/workspace-context", () => ({
  useWorkspaceView: () => ({
    mode: "conversation",
    conversationMaximized: false,
  }),
  useWorkspaceActions: () => ({ toggleConversationMaximized: vi.fn() }),
}))
vi.mock("@/contexts/active-folder-context", () => ({
  useActiveFolder: () => ({ activeFolder: null }),
}))
vi.mock("@/contexts/workbench-route-context", () => ({
  useWorkbenchRoute: () => ({ openConversations: vi.fn() }),
}))
vi.mock("@/hooks/use-conversation-attention", () => ({
  useAwaitingAnswer: () => null,
}))

import { TileScrollContainer } from "@/components/conversations/tile-scroll-container"
import { TabBar } from "./tab-bar"

function GroupViewport({ groupId }: { groupId: string }) {
  const tiled = useTabStore((s) => !!s.tileByGroup[groupId])
  return (
    <TileScrollContainer canTile={tiled}>
      <div data-testid="tile-row">
        {[11, 12].map((id) => (
          <div key={id} data-tile-scroll-item="">
            session {id}
          </div>
        ))}
      </div>
    </TileScrollContainer>
  )
}

beforeEach(() => {
  localStorage.clear()
  resetFolderTabsStore()
  resetTabStore()
  resetAppWorkspaceStore()
  const folders = [1, 2].map((id) => ({
    id,
    name: `repo${id}`,
    path: `/repo${id}`,
  })) as FolderDetail[]
  useAppWorkspaceStore.setState({
    folders,
    allFolders: folders,
    foldersHydrated: true,
  })
  useTabStore.getState().openTab(1, 11, "claude_code", true)
  useTabStore.getState().openTab(1, 12, "claude_code", true)
})

afterEach(cleanup)

describe("TabBar tile menu with the real store", () => {
  it.each([
    [false, false],
    [true, false],
    [false, true],
    [true, true],
  ])(
    "toggles tiling repeatedly (folder tabs: %s, split: %s)",
    async (enabled, split) => {
      const user = userEvent.setup()
      useFolderTabsStore.getState().setEnabled(enabled)
      useFolderTabsStore.getState().activateScope(1)
      if (split) {
        useTabStore.getState().openTab(1, 13, "claude_code", true)
        useTabStore
          .getState()
          .splitTab("conv-1-claude_code-13", "right", { move: true })
      }
      const groupId = leafIds(useTabStore.getState().groupLayout)[0]
      render(
        <NextIntlClientProvider locale="en" messages={enMessages}>
          <TabBar groupId={split ? groupId : undefined} />
          <GroupViewport groupId={groupId} />
        </NextIntlClientProvider>
      )
      const row = screen.getByTestId("tile-row")
      const host = row.parentElement!.parentElement!
      const openMenu = () =>
        user.pointer({
          target: screen.getAllByRole("tab")[0],
          keys: "[MouseRight]",
        })
      const select = (name: string) =>
        user.click(screen.getByRole("menuitem", { name }))

      for (let iteration = 0; iteration < 3; iteration++) {
        await openMenu()
        await select(enMessages.Folder.tabs.tileDisplay)
        expect(useTabStore.getState().tileByGroup[groupId]).toBe(true)
        expect(OverlayScrollbars.valid(OverlayScrollbars(host))).toBe(true)

        await openMenu()
        await select(enMessages.Folder.tabs.untileDisplay)
        expect(useTabStore.getState().tileByGroup[groupId]).toBe(false)
        expect(OverlayScrollbars.valid(OverlayScrollbars(host))).toBe(false)
        expect(screen.getByTestId("tile-row")).toBe(row)
      }

      await openMenu()
      expect(
        screen.getByRole("menuitem", {
          name: enMessages.Folder.tabs.tileDisplay,
        })
      ).toBeInTheDocument()
      expect(
        screen.queryByRole("menuitem", {
          name: enMessages.Folder.tabs.untileDisplay,
        })
      ).not.toBeInTheDocument()
      await user.keyboard("{Escape}")

      if (enabled) {
        act(() => {
          useFolderTabsStore.getState().activateScope(2)
          useFolderTabsStore.getState().activateScope(1)
        })
        expect(useTabStore.getState().tileByGroup[groupId]).toBe(false)
      }
    }
  )
})
