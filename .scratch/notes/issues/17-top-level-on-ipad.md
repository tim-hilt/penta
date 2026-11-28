# 17: Back to the top level on iPad

Spec: .scratch/notes/spec.md
**ADRs:** none

**Status:** done

**What to build:** In the tree beside the editor, a click beside the rows selects the top level again on Mac and web (stories 2, 36), so that "+" and New Folder add there. iPad's List doesn't deselect on such a tap: once a Folder is selected, the top level is only reached by opening a top-level Note. Find a native way back there on iPad.

- [x] iPad selects the top level without a top-level Note to open

## Comments

A tap below the tree's last row selects the top level, as a click there does on Mac and web: a clear overlay over that space, as the List itself ignores such taps.
