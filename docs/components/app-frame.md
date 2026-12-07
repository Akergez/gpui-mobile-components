# AppFrame: the window's frame

`fiber::frame` · [index](../README.md)

Put one `AppFrame` at the top of each window's root view. It draws three things:

1. **The bar across the top.** On a desktop this is Material's window chrome: the low container, no hairline under it, 44 px tall, holding the application's tile and its name, then whatever the frame is given — a search box with its shortcut, the window's commands. With `headline` it becomes a **rich header**, 64 px tall: the page's title and subtitle on one line after the tile, and the page's [ButtonGroup](button-group.md) in `bar`. On Linux and Windows it is Material's own bar: a 12 dp leading inset, the drag area and the double-click, and round window controls of `control_large` (40 px) with 2 px between them and Material's state layers — the close one in the error colour on hover. macOS keeps gpui-kit's `TitleBar` for the traffic lights; Android uses `gpui_android_glue::chrome::title_frame`. In the touch skin on a phone there is no strip at all, only the status bar's room; each page's [Screen](screen.md) app bar sits right under it. A desktop drawn in the touch skin (a preview) keeps a 44 px strip for the window controls, but not the rich header: its page's app bar is the only header.

The rich header never pushes the commands or the window controls out. When the window is not Expanded, the subtitle is dropped and the title is cut; the search box, which no longer fits whole, is dropped too. The commands keep their room and, on a narrow window, their words become icons.
2. **The content**, usually [Destinations](destinations.md) or a [Navigator](navigator.md).
3. **The layers over everything**: the stack of touch [sheets](sheet.md) and the [snackbar](notice.md), which both skins show. gpui-kit's own dialogs and popovers are drawn by its `Root` above these. Without an `AppFrame` a window shows no touch sheets and no snackbars.

A desktop also has a **status bar** along the bottom: 28 px of the low container for what is true of the window right now. A phone has the system's own bars instead, so the frame draws none there.

## API

```rust
impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        AppFrame::new("Matterfast")
            .search("Search", Some("⌘K".into()), move |window, cx| open_search(window, cx))
            .bar(commands)             // desktop title bar content after the title
            .status_bar(status_left, Some(status_right)) // a desktop's status bar
            .edge_to_edge(true)          // content keeps clear of bars and keyboard itself
            .child(destinations)
    }
}
```

- `search(placeholder, shortcut, on_press)` draws a pill search box in the title bar with the keyboard shortcut that opens it at its end: a desktop's ⌘K. `on_press` runs when it is pressed; the binding itself is the application's own.
- `headline(title, subtitle)` makes the window's bar a rich header: 64 px, the page's title and what it is about on one line after the application's tile, with `bar`'s commands at the right before the window's controls. Pair it with `Screen::header(false)` so the page does not say its title twice and puts its commands in the header's group instead. A desktop only.
- `status_bar(left, right)` draws the status bar along the bottom of a desktop window: what is true of the window right now on the left (a selection, a count) and on the right (the zoom, a hint). It is not drawn on a phone.

`title_bar(false)` leaves the title bar to the pages: each page's [Screen](screen.md) with `in_title_bar(true)` draws it (aiddiction's layout). On a phone in the touch skin it changes nothing.

`edge_to_edge(true)` says the content handles the bottom insets itself, as [Destinations](destinations.md) does. Without it the frame pads the bottom by `Insets::typing()`.

## Built on

- `gpui_android_glue::chrome::title_frame`
- `gpui_android_glue::insets`
- the crate's per-window layer stack (`layers.rs`)
