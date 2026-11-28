# 12: Text copied with a picture of itself pastes as text

Spec: .scratch/markdown/spec.md
**ADRs:** ADR-0029

**Status:** needs-triage

**Blocked by:** None

**What's wrong:** On Apple and web, the Description editor takes a picture over text whenever the pasteboard holds one (`MarkdownTextView.paste`, `DescriptionField.take`). Some apps (Office, Numbers) copy text together with a picture of it, so pasting their text adds an Image instead (story 56). Found in review.

- [ ] Plain text beside a picture on the pasteboard pastes as text on Apple and web, while image files (Finder, Files) and screenshots still paste as Images
