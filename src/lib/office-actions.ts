import {
  BarChart3,
  Box,
  Clapperboard,
  FileSpreadsheet,
  FileText,
  GraduationCap,
  Presentation,
  Rocket,
  TrendingUp,
  type LucideIcon,
} from "lucide-react"

/**
 * An Office skill shortcut (OfficeCLI or a bundled expert) in the composer "+" menu.
 */
export interface OfficeAction {
  /** Stable id; also the i18n label key (`<id>`) under
   *  `Folder.chat.welcomePanel.quickActions`. */
  id: string
  icon: LucideIcon
  /** i18n key under `Folder.chat.welcomePanel.quickActions` for the localized
   *  prompt template injected on click. */
  promptKey: string
  /** Bundled skill invocation id, used as the leading badge on click. */
  skillId: string
  /** Skill settings destination; existing OfficeCLI actions default to Office Tools. */
  settingsSection?: "experts" | "office-tools"
}

/**
 * Every office skill, in display order; the composer "+" menu lists them all
 * in one submenu.
 */
export const OFFICE_ACTIONS: OfficeAction[] = [
  {
    id: "excel",
    icon: FileSpreadsheet,
    promptKey: "prompts.excel",
    skillId: "officecli-xlsx",
  },
  {
    id: "word",
    icon: FileText,
    promptKey: "prompts.word",
    skillId: "officecli-docx",
  },
  {
    id: "ppt",
    icon: Presentation,
    promptKey: "prompts.ppt",
    skillId: "officecli-pptx",
  },
  {
    id: "comicProduction",
    icon: Clapperboard,
    promptKey: "prompts.comicProduction",
    skillId: "comic-production",
    settingsSection: "experts",
  },
  {
    id: "pitchDeck",
    icon: Rocket,
    promptKey: "prompts.pitchDeck",
    skillId: "officecli-pitch-deck",
  },
  {
    id: "morph",
    icon: Clapperboard,
    promptKey: "prompts.morph",
    skillId: "morph-ppt",
  },
  {
    id: "morph3d",
    icon: Box,
    promptKey: "prompts.morph3d",
    skillId: "morph-ppt-3d",
  },
  {
    id: "academic",
    icon: GraduationCap,
    promptKey: "prompts.academic",
    skillId: "officecli-academic-paper",
  },
  {
    id: "financial",
    icon: TrendingUp,
    promptKey: "prompts.financial",
    skillId: "officecli-financial-model",
  },
  {
    id: "dashboard",
    icon: BarChart3,
    promptKey: "prompts.dashboard",
    skillId: "officecli-data-dashboard",
  },
]
