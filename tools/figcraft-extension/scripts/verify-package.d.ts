declare module "*.mjs" {
  export function verifyPackage(distDir: string): {
    toolCount: number
    frameEntry: string
    wasmFiles: string[]
    skillFiles: string[]
    absolutePathLeaks: string[]
  }
}
