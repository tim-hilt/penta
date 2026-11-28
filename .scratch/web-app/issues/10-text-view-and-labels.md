# 10: Text view and Labels

Spec: .scratch/web-app/spec.md
**ADRs:** ADR-0006

**Blocked by:** 03, 05

**Status:** done

**What to build:** With the text Tool a tap opens the Text view on empty Canvas or on the text there; a double-tap on a text edits it; a double-tap on a shape (or Enter on a selected shape with a keyboard) edits its Label. The Text view is a `<textarea>` in Excalifont at the position, size, zoom and style the core reports, so the system keyboard, autocorrect and dictation work. A tap elsewhere commits as one undo step; empty text is not kept.

- [x] Text view ported from the Swift `TextEditorOverlay`, following the core's text editor description live (zoom, pan, wrapping width)
- [x] Excalifont loaded as a web font for the `<textarea>`
- [x] On phones the Canvas stays usable while the keyboard is up (port of `KeyboardAvoidance` with the visual viewport)
- [x] Node tests ported from `TextEditingTests` where they test the client
