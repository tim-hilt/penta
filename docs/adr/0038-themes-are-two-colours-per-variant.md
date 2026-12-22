# Themes are two colours per variant; the rest is derived

> Superseded by ADR-0047: there are no Themes, only an Accent Color.

A Theme is a background and a text colour for Light and for Dark mode. Surfaces, fills, dividers, secondary text and the accent are mixed from the two by fixed percentages, the same on web and native, so a user can design a Custom Theme with four pickers and no Theme can be inconsistent. The cost: no hand-tuned palettes per Theme (and no contrast guarantee; presets are tested, Custom Themes are the user's call). The default Penta Theme keeps its hand-picked values.
