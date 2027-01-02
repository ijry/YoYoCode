import { describe, expect, it } from "vitest"

import {
  classifyDesignPrompt,
  designCoreInstructions,
  routerInstructions,
  domainInstructions,
  loadDesignSkill,
} from "../src/skill-router"

describe("FigCraft design skill router", () => {
  it.each([
    ["做一个移动端登录页面", "mobile"],
    ["设计一个 SaaS 后台数据表格", "dashboard"],
    ["做一个产品官网 landing page", "landing"],
    ["把这个设计稿转成 React Tailwind 页面", "design-to-code"],
    ["做一张活动宣传海报", "poster"],
    ["设计一个设置页面", "ui"],
  ] as const)("routes %s to %s", (prompt, domain) => {
    expect(classifyDesignPrompt(prompt)).toBe(domain)
  })

  it("uses conversion routing before a generic website route", () => {
    expect(classifyDesignPrompt("把这个官网设计稿转成 HTML 和 Tailwind")).toBe(
      "design-to-code"
    )
  })

  it("does not inject design rules for unrelated prompts", () => {
    expect(classifyDesignPrompt("修复 Rust 编译错误")).toBeNull()
  })

  it("loads non-empty core and domain guidance", () => {
    expect(routerInstructions()).toMatch(/routing|路由/i)
    expect(designCoreInstructions()).toMatch(/structure|结构/i)
    expect(domainInstructions("ui")).toMatch(/typography|字体/i)
    expect(loadDesignSkill("design-core")).toContain("FigCraft")
  })
})
