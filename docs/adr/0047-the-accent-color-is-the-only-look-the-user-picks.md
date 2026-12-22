# The Accent Color is the only look the user picks

Supersedes ADR-0038.

The user picks one Accent Color, kept per Device; page, surfaces and text are the system's or fixed neutrals. The core derives the shades each mode shows (accent, checked fill and its ink, divider), so web and native can't drift: the hue stays, the HSL lightness moves only until the accent reads at 4.5:1 in that mode. The default forest green keeps its hand-picked shades.

Themes went because a second set of page and text colours had to be painted over the system's look on every surface, and Custom Themes needed an editor, a store and Sync. The cost: `Themes/` files made before stay in the user's storage, unread.
