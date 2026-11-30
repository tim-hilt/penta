# Themes

Status: ready-for-agent
**ADRs:** ADR-0038, ADR-0010, ADR-0017

## Problem Statement

The app has one look: Excalidraw's purple accent on a light or dark background. The user cannot make the app feel like theirs, and has no way to try other looks.

## Solution

Settings gets a **Theme** section under Appearance: a grid of **Preview cards**, one for Excalidraw (the default) and one for each provided Theme (Butter, Amber, Mint, Peach, Olive, Forest, Sky, Aubergine, Gold, Lime, Orchid). Each card shows its background, with its name in its text colour, in the variant now in effect. Choosing a card recolours the whole app at once. The user can also make **Custom Themes**: start from a copy of any Theme, name it, pick four colours (background and text, for Light and for Dark mode) with both variants previewed, and have it on all their Devices. Custom Themes can be removed; provided ones cannot. The chosen Theme is per Device.

A Theme is only two colours per variant; surfaces, fills, dividers, secondary text and accent are derived from them (ADR-0038). A Theme colours the chrome and the text of Task Descriptions, Note Bodies and Articles. Drawings, exports, Book pages, Highlight Colors, Tag Colors, the destructive and priority colours are not themed.

## User Stories

1. As a user, I want to pick a Theme in Settings, so that the app looks the way I like.
2. As a user, I want each Preview card to show the Theme's background and its name in its text colour, so that I see the Theme before choosing it.
3. As a user, I want the Preview cards to show the Light or Dark variant that is in effect, so that they match what I would get.
4. As a user, I want the cards to flip when I change Appearance, so that I never see a stale preview.
5. As a user, I want choosing a card to apply the Theme immediately, so that I need no separate Apply step.
6. As a user, I want the selected card marked, so that I know which Theme is active.
7. As a user, I want Excalidraw to stay the default, so that nothing changes until I choose.
8. As a user, I want Appearance (System, Light, Dark) to stay independent of the Theme, so that every Theme works in both modes.
9. As a user, I want Tasks, Notes and Bookmarks lists, sheets and toolbars in the Theme, so that the app looks consistent.
10. As a user, I want Task Descriptions, Note Bodies and Articles to use the Theme's text colour, with markers, quotes and code fences in derived tints, so that reading matches the Theme.
11. As a user, I want my Drawings, their exports and Book pages unchanged by a Theme, so that Themes never alter my content.
12. As a user, I want Highlight Colors, Tag Colors and the destructive and priority colours kept, so that their meaning stays clear.
13. As a user, I want the chosen Theme remembered on this Device, so that it is there next launch.
14. As a user, I want the chosen Theme not synced, so that my Mac and my phone can look different.
15. As a user, I want a "+" card that creates a Custom Theme as a copy of the selected Theme, named "<Name> copy", so that I start from something I like.
16. As a user, I want Duplicate on provided Themes, so that I can tweak one without losing it.
17. As a user, I want to edit a Custom Theme's name and its four colours with native colour pickers, so that I design exactly my look.
18. As a user, I want both variants previewed side by side while I edit, so that I see Light and Dark together.
19. As a user, I want edits applied live and saved on Done, with Cancel reverting, so that I can experiment safely.
20. As a user, I want no contrast numbers in the editor, so that I decide what looks good.
21. As a user, I want names trimmed, and a " 2" suffix when a name is already taken, so that Themes are distinguishable without errors.
22. As a user, I want to delete a Custom Theme, so that I can tidy up.
23. As a user, I want provided Themes to be neither editable nor removable, so that they are always there.
24. As a user, I want to fall back to Excalidraw, silently, when the Theme I use is deleted here or on another Device, so that the app is never without a Theme.
25. As a user, I want Custom Themes to appear on all my Devices through Cloud Backing, so that I design once.
26. As a user, I want the same Custom Theme edited on two Devices to resolve to the latest edit, and a deleted one not to come back, so that Devices converge.
27. As a user without Cloud Backing, I want Custom Themes to work locally, so that they need no account.
28. As a Mac, iPhone, iPad and web user, I want the same Themes and the same colours everywhere, so that the app is one product.
29. As a maintainer, I want every provided Theme checked for contrast, with failures reported, so that unreadable presets are caught.
30. As a maintainer, I want the derivation shared by one definition of mix percentages, so that web and native cannot drift.

## Implementation Decisions

- **Theme model**: id, name, and four colours (light background, light text, dark background, dark text), all plain `#rrggbb`, no alpha. Provided Themes are a fixed table with the 11 given colour pairs; Excalidraw is the existing hand-picked table, kept as is.
- **Derivation** (all Themes except Excalidraw), by mixing text into background: page 0%, island/sheet about 6%, control fill about 10%, divider/border about 16%, checked/selected fill about 20%, secondary text and markers about 60% (text into background). Accent is the text colour; text on the accent is the background. Percentages are defined once and mirrored on web and native.
- **Chrome tokens on web**: the existing token set stays; a Theme supplies its values like the Excalidraw table does today, and the form-control colour scheme follows Light/Dark mode.
- **Native**: a Theme palette is an environment value that views read for backgrounds, list row backgrounds, text, secondary text and accent. Lists and forms hide the system background and set explicit ones. System-owned chrome (alerts, share sheet, context menus, Mac title bar) stays as the system draws it. The global accent follows the Theme where the system allows.
- **Text surfaces**: the Live Preview editor (Task Description and Note Body) and the Article reader take text, secondary (markers, quotes) and control-fill (code fences) from the palette, on web and native.
- **Hard-coded neutrals**: the translucent black/grey borders and fills in the web stylesheet that sit on themed surfaces move to derived steps; shadows stay black. Semantic colours (destructive red, priorities, Tag Colors, Highlight Colors) are unchanged.
- **Choice**: stored per Device, like Appearance; unknown or deleted id means Excalidraw.
- **Custom Themes**: created, edited, duplicated and deleted in Settings. Names are trimmed, non-empty, made unique with a " 2" suffix (against provided and custom names). Edits are live and committed on Done; Cancel restores. Colour input is the native colour control (web `input type=color`, SwiftUI `ColorPicker` without opacity).
- **Sync**: a Custom Theme is an App-level item (not a Context's) synced by Cloud Backing as one file per Theme, last-writer-wins per whole Theme, deletions through the existing delete mechanism of the cloud crate. The Cloud Backing glossary entry already covers Custom Themes. Storage and merge belong in the shared Rust layer so web and native share them (ADR-0017).
- **Settings UI**: Theme fieldset under Appearance with the Preview card grid, "+" card, per-card Edit/Duplicate/Delete as applicable.

## Testing Decisions

- Test external behaviour: the palette a Theme yields for a mode, what Settings shows and does, what syncs; not CSS or view internals.
- **Derivation and Theme table** (unit, web and Swift): derived steps for known inputs; Excalidraw unchanged from today's values; the two platforms' expected values identical. Prior art: the existing chrome colour tests on both platforms.
- **Contrast** (unit): every provided Theme variant, and the destructive red against each background, against 4.5:1; failures are reported to the user, colours are not silently changed.
- **Choice and Custom Theme store** (unit): per-Device choice, fallback to Excalidraw, unique names, duplicate, delete. Prior art: the Appearance tests.
- **Settings** (web component test, native UI test): cards show the variant in effect and flip with Appearance; choosing applies; create/edit/cancel/done/delete. Native UI tests run one at a time via `make test-ui ONLY=...`.
- **Sync** (Rust, in-source tests): a Custom Theme round-trips, last-writer-wins on concurrent edits, a deletion does not resurrect. Prior art: the cloud crate's merge tests.
- **Visual check**: `make screenshot` on mac, ipad and iphone for a light and a dark Theme.

## Out of Scope

- Theming Drawings, exports, Book pages, Highlight Colors, Tag Colors, destructive or priority colours.
- Recolouring system-owned native chrome.
- Syncing the chosen Theme.
- Per-colour merging, alpha, gradients, import/export or sharing of Themes.
- A contrast display in the editor.
- Renaming Appearance or changing Dark mode's meaning.

## Further Notes

- Native is the larger half: about 160 colour sites use system colours today.
- Suggested slicing: (1) derivation, table and web chrome with the provided Themes and Settings cards; (2) text surfaces and neutrals on web; (3) native palette and Settings; (4) Custom Theme editor, store and delete; (5) sync.
