# 02: The web app's UI in Inter

Spec: .scratch/fonts/spec.md
**ADRs:** ADR-0048

**Blocked by:** 01

**Status:** ready-for-agent

**What to build:** The whole web app is set in a bundled Inter instead of the browser's `system-ui`, so that the Canvas can use the same font later. It works offline. Text in scripts Inter lacks shows in the system's font.

The file is a variable font with the weight axis, the optical size fixed at 14 and Regular as the default instance, cut down to Latin, punctuation, arrows and maths. The kerning stays.

- [ ] Inter and its licence are in the repo, and the fonts document says how the file is made
- [ ] Every place that names `system-ui`, also in text drawn from scripts, uses Inter with `system-ui` as the fallback
- [ ] All weights the UI uses come from the one file
- [ ] The web build, the Docker image and the offline precache include it
- [ ] The file is at most about 260 KB (130 KB gzipped)
- [ ] A browser test checks that the UI's text is in Inter once loaded
- [ ] Checked by eye at desktop and phone widths, in Light and Dark mode
