# 06: Dark launch screen

Spec: .scratch/dark-mode/spec.md
**ADRs:** ADR-0010, ADR-0008

**Blocked by:** None (can start immediately)

**Status:** done

**What to build:** The launch screen uses the dark Canvas colour (the transform of `#ffffff`) in dark mode and white in light mode, so the app doesn't flash white when it opens. The app icon is unchanged.

- [x] iPhone and iPad launch screen background follows the appearance
- [x] Launching in dark mode shows no white flash before the first frame
- [x] App icon unchanged in both appearances
