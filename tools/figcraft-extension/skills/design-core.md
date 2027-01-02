# FigCraft Design Core

FigCraft design workflow: inspect first, then build structure, content, style, and verify.

- Confirm the live FigCraft panel is available before mutating the canvas.
- Read `inspect_document` and use `list_commands`/`get_node` when the existing structure matters.
- Build semantic frames, sections, components and text hierarchy before decorative polish.
- Prefer `batch` for a coherent section so the change is one undo step.
- Use a deliberate spacing scale, alignment, typography hierarchy, contrast and meaningful states.
- Reuse consistent colors, type sizes, radii and shadows; do not scatter arbitrary values.
- Include loading, empty, error, disabled or hover states when the task needs interaction.
- After a major section, use `inspect_document` and `screenshot` to check structure and visual balance.
- Fix overflow, misalignment, weak hierarchy and unreadable contrast before adding decoration.
- Save the finished `.figcraft` file in the current conversation workspace.

Avoid generic AI patterns: random purple gradients, excessive rounded cards, equal-weight text everywhere, isolated rectangles without layout relationships, and placeholder copy that hides the intended information hierarchy.
