# 11: Save As again keeps the numbered name on Apple

Spec: .scratch/disk-files/spec.md
**ADRs:** ADR-0040

**Status:** ready-for-agent

**What is wrong:** with Drawings "arch" and "arch 2", Save As… of "arch 2" to `arch.excalidraw` renames it to "arch 3" on Apple: `DrawingStore.saveAs` counts the Drawing's own name as taken. The web app leaves it out (`renameDistinct`) and keeps "arch 2". Found by reading the code while moving the naming rules to the core.

- [ ] Save As… keeps the Drawing's own name where that is the next free one, on Apple as on the web
