import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs"
import { dirname, join } from "node:path"

const FORBIDDEN = [/__TAURI_INTERNALS__/g, /ardot\.tencent\.com/gi, /X-WorkBuddy-Session-Id/gi, /X-WorkBuddy-Welcome-Mode/gi]

function scrubHtml(html) {
  let output = html
  const hostBridge = `window.figcraftOtools = { available: function () { return true; }, theme: function () { return ""; }, language: function () { return ""; }, openFiles: function () { return Promise.reject(new Error("figcraft_unsupported_file_io")); }, pickSavePath: function () { return Promise.reject(new Error("figcraft_unsupported_file_io")); }, writeHostFile: function () { return Promise.reject(new Error("figcraft_unsupported_file_io")); } };`
  output = output.replace(/\/\*\s*\*[\s\S]*?\/\*\*?\/|\/\*\s*\*[\s\S]*?\/\/ <otools-mcp-bridge>/m, (block) => block.includes("// <otools-mcp-bridge>") ? `${hostBridge}\n// <otools-mcp-bridge>` : block)
  for (const pattern of FORBIDDEN) output = output.replace(pattern, "")
  output = output.replace(/window\.figcraftOtools\s*=\s*\{[\s\S]*?\};?/m, hostBridge)
  return output
}

export function adaptFigCraftUi(options) {
  const sourceDir = options.sourceDir
  const destinationDir = options.destinationDir
  mkdirSync(destinationDir, { recursive: true })
  for (const entry of ["index.html", "app.js", "favicon.svg"]) {
    const source = join(sourceDir, entry)
    if (!existsSync(source)) continue
    const target = join(destinationDir, entry)
    mkdirSync(dirname(target), { recursive: true })
    if (source !== target) cpSync(source, target)
  }
  const htmlPath = join(destinationDir, "index.html")
  if (!existsSync(htmlPath)) throw new Error(`FigCraft entry missing: ${htmlPath}`)
  let html = scrubHtml(readFileSync(htmlPath, "utf8"))
  const bridge = options.bridgeScript ?? `
<script>
(function () {
  var unsupported = function () { return Promise.reject(new Error("figcraft_unsupported_file_io")); };
  var context = { theme: function () { return ""; }, language: function () { return ""; } };
  window.__yoyocodeFigCraftHostBridge = {
    available: function () { return true; },
    theme: function () { return context.theme(); },
    language: function () { return context.language(); },
    openFiles: unsupported,
    pickSavePath: unsupported,
    writeHostFile: unsupported,
  };
})();
</script>`
  const script = options.bridgeScript ? `<script>${options.bridgeScript}</script>` : bridge
  html = html.replace(/<\/body>/i, `${script}\n</body>`)
  writeFileSync(htmlPath, html)
}





