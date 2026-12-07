# Destinations: the application's sections

`fiber::destinations` · [index](../README.md)

`Destinations` holds the top-level sections (Inbox, Projects, Settings; Records, Categories, Charts), with a count of what waits in each, and the page of the selected one.

| Width | Pointer | Touch |
|---|---|---|
| Compact | a bar along the bottom | Material navigation bar: a pill on the selected icon, labels, counts |
| Medium | an icon rail with tooltips, stretched into the sidebar by the split handle | a navigation rail; the primary command on top |
| Expanded | a sidebar with icons, labels and counts; the header (account or server switcher) on top; pinned items at the bottom | a navigation rail with labels |

Both skins draw Material's navigation: the bar along the bottom is the surface container with no edge above it; the rail is the low container with no right border, each item a 56 × 32 dp pill holding a 20 dp icon with its label below; a drawer's item is a full-radius pill of `control_large` (40 px) on a desktop and of `target` (48 dp) under a finger, in the secondary container when it is open — with the same 20 dp icon as the rail. The rail's primary command is a Material FAB (56 dp, 16 dp corner, primary container, a 22 dp icon), not a round icon button; the sidebar's is the extended FAB with the same 22 dp icon, so folding changes the shape, never the icon's size.

| Pointer, Expanded | Pointer, Medium | Touch, Compact | Touch, Medium |
|---|---|---|---|
| ![](../images/desktop-lists.png) | ![](../images/medium-lists.png) | ![](../images/phone-lists.png) | ![](../images/tablet-lists.png) |

The navigation bar belongs to a section's first page: it is the page's *foot* (`Destinations::bar(window, cx)`, given to `Navigator::bar`). Because the page draws it, the bar goes with the page — a gesture of back reveals it together with the page it goes to, rather than appearing after the gesture has ended — and it is never laid over a deeper page, which gets the whole height and back. With the bar, the bar keeps the system's navigation-bar room and goes under the keyboard while the page rises above it; a deeper page keeps that room itself (see [Insets](insets.md)). Use it inside an `AppFrame::edge_to_edge(true)`.

## API

```rust
let sections = Destinations::new("sections", selected_key)
    .header(server_switcher)                       // sidebar only
    .primary(Command::new("new-chat", "New chat").icon(IconName::Plus).action(NewChat))
    .destination(Destination::new("inbox", "Inbox", IconName::Inbox).count(waiting, true))
    .destination(Destination::new("projects", "Projects", IconName::Folder))
    .destination(Destination::new("settings", "Settings", IconName::Settings).pinned())
    .on_select(move |key, _, cx| navigator.update(cx, |n, cx| n.replace_root(route_for(key), cx)));

// The bar is the page's foot: the compact window's navigation bar, drawn by
// the navigator under the section's first page and moving with it.
let bar = sections.bar(window, cx);
let pages = Navigator::new("pages", &navigator, render_page).bar(bar);
AppFrame::new("App").edge_to_edge(true).child(sections.content(pages))
```

- `expanded(true|false)`: stretches the navigation out into the sidebar, or draws it as the rail, when the window is wide enough for either. The items are the same height and the same distance apart in both drawings, so nothing moves up or down. A narrow window and a finger keep the rail.
- `nav_width(Some(rems))` fixes the navigation's width: the rail's own, the sidebar's, or anything between. `None` follows the width class.
- `on_resize(callback)`: draws the design kit's split handle — an 8 dp strip with a grip — beside the navigation on a Medium or Expanded window (a compact one has no room for both) and reports the navigation's width in rems on every step of the drag. The edge follows the pointer 1:1, clamped to the rail's width and `viewport − 24 rem`; at the rail's width the navigation folds. A click is not the way to toggle: the handle is dragged.
- `on_expand(callback)` is the two-state fallback for owners that only need folded/stretched; the handle reports the crossing once.
- `prefer_rail(true)`: a rail even where a sidebar fits. This is for an application whose sections' pages bring their own list column, as aiddiction's inbox, projects and settings do; a sidebar would be a second list beside it.
- `header(..)` heads the sidebar or the rail. In a rail it should be no wider than an item, for example a square [Avatar](identity.md) for the server.
- `count(n, urgent)`: `urgent` (danger colour) only for what waits on the person: mentions, a question from an agent. Other counts use the primary colour.
- The key is the section's stable name. Each destination's element id is its key, so tests and scenarios can press `"settings"`.
- On a compact window the page's [Screen](screen.md) draws the primary command as its FAB; give it to the root page's screen as well.
- The navigation bar along the bottom is a cached view: GPUI reuses it from the previous frame while a page scrolls above it, and draws it again only when a label, a count, the selection or the colours change. A press always reaches the latest `on_select`.

| aiddiction's desktop: `prefer_rail` + `header`, pages in the title bar |
|---|
| ![](../images/aiddiction-person.png) |

## Built on

[Palette](palette.md) for the containers, the pill and the state layers, [Count](identity.md), Material's tooltip (the inverse surface, 4 dp corners, no outline) for the rail's items.

## Replaces

aiddiction `ui/nav.rs` (`render_rail`, `render_tabs`, `render_fab`); money-manager's sidebar and bottom bar in `workspace/render.rs`.

## Tests

`tests/ui.rs`: `choosing_a_destination_replaces_the_stack` covers both skins (desktop sidebar, phone navigation bar); `a_rail_can_be_preferred_on_a_desktop_and_carries_the_header`.
