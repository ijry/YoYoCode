import { readFileSync } from "node:fs"
import { join } from "node:path"

export type DesignDomain =
  | "ui"
  | "mobile"
  | "landing"
  | "dashboard"
  | "poster"
  | "design-to-code"

const SKILL_FILES: Record<string, string> = {
  "design-router": "design-router.md",
  "design-core": "design-core.md",
  ui: "ui-design.md",
  mobile: "mobile-design.md",
  landing: "landing-page.md",
  dashboard: "dashboard-design.md",
  poster: "poster-design.md",
  "design-to-code": "design-to-code.md",
}

const DESIGN_HINT =
  /(design|ui|ux|page|screen|dashboard|landing|website|poster|banner|prototype|component|design system|figma|figcraft|设计|页面|界面|网站|官网|落地页|后台|海报|原型|组件|设计系统|出码|转代码|生成HTML)/i
const CODE_HINT =
  /(to code|html|css|react|tailwind|pixel[- ]perfect|frontend|extract tokens|生成html|转代码|出码|转应用|提取token)/i
const MOBILE_HINT =
  /(mobile|ios|android|app|mini[- ]program|phone|移动端|手机|小程序|安卓|苹果)/i
const POSTER_HINT =
  /(poster|banner|cover|logo|illustration|campaign|海报|横幅|封面|logo|插画|活动视觉)/i
const LANDING_HINT =
  /(landing|homepage|home page|official site|marketing|website|官网|首页|落地页|营销页)/i
const DASHBOARD_HINT =
  /(dashboard|admin|analytics|data table|table|后台|仪表盘|数据表|表格|数据看板)/i

function skillRoot(): string {
  return process.env.CODEG_FIGCRAFT_SKILL_ROOT ?? join(process.cwd(), "skills")
}

export function loadDesignSkill(name: string): string {
  const file = SKILL_FILES[name]
  if (!file) throw new Error(`unknown FigCraft design skill: ${name}`)
  return readFileSync(join(skillRoot(), file), "utf8").trim()
}

export function routerInstructions(): string {
  return loadDesignSkill("design-router")
}

export function designCoreInstructions(): string {
  return loadDesignSkill("design-core")
}

export function domainInstructions(domain: DesignDomain): string {
  return loadDesignSkill(domain)
}

export function classifyDesignPrompt(text: string): DesignDomain | null {
  if (!DESIGN_HINT.test(text)) return null
  if (CODE_HINT.test(text)) return "design-to-code"
  if (MOBILE_HINT.test(text)) return "mobile"
  if (POSTER_HINT.test(text)) return "poster"
  if (LANDING_HINT.test(text)) return "landing"
  if (DASHBOARD_HINT.test(text)) return "dashboard"
  return "ui"
}
