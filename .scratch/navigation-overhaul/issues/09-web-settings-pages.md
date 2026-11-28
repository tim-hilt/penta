# 09: Web Settings as pages

Spec: .scratch/navigation-overhaul/spec.md
**ADRs:** ADR-0018

**What to build:** Settings becomes a page in the content area instead of a dialog, at `/settings`, `/settings/tags` and `/settings/cloud-backing`, structured like the native root: Appearance inline, then Tags and Cloud Backing (with its status). The browser's back and forward move between them, and the addresses work on a first visit and after a reload.

**Blocked by:** 08

**Status:** done

- [x] `Navigation` knows the Settings destinations next to the Contexts (`Navigation.test.ts`)
- [x] Server fallbacks serve the Settings paths (ADR-0018)
- [x] The Settings dialog is removed
- [x] Checked in a browser at wide and phone widths
