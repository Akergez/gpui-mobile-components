# Primitives: what an application builds its own parts from

`fiber::prim`, `fiber::colors` · [index](../README.md)

An application has parts no intent is: aiddiction's agent steps, its plan, its board, its diffs. It builds them itself, from the primitives below and gpui's `div`, and never from gpui-kit's components. Such a part then looks like the rest in either skin without asking which one it is in.

| Primitive | What it is |
|---|---|
| `cx.colors()` ([`Colors`]) | the colours by role, resolved from [`Palette`](palette.md) in both skins: `text`, `muted`, `surface`, `raised`, `sunken`, `border`, `accent`/`on_accent`, `hover`, `pressed`, `mine`/`on_mine`, `danger`/`on_danger`, `focus`, `nav`/`on_nav`/`nav_selected`/`nav_border`, the tones, `chart`, `mono_font` |
| `cx.scale()` ([Scale](scale.md)) | lengths: `target`, `row`, the radii, the type sizes, and the room between things: `space_xs` to `space_xl` |
| `Icon`, `IconName`, `Sizable` | the system's icons (gpui-kit's set), `.xsmall()`/`.small()` |
| `Lucide` | the whole Lucide catalog, for an icon the system's set does not name; `AllAssets` is where their files are, for the application's asset source |
| `row()`, `column()` | flex boxes; the gap is the scale's |
| `surface(Surface::Card \| Elevated \| Outlined \| Panel \| Well, cx)` | Material's three cards and the two boxes of an application's own: `Card` (the filled card: the surface container, no outline — what is drawn when none is named), `Elevated` (the low container with elevation 1), `Outlined` (the surface with an outline-variant edge), `Panel` (the low container, holds cards), `Well` (the highest container, a field's corners, for machine text) |
| `pressable(id, cx)` | a row that can be pressed: the hover layer under a pointer, the pressed state layer under a press, in either skin. `testable(el)` finishes it so a UI test finds it by its id |
| `key_pressable(id, window, cx)` | a pressable the keyboard reaches too: Tab stops on it, Enter or Space presses it, a ring shows the focus. For the cells of a grid to choose from (a form's categories, a category's icons) |
| `Tile::new(icon, color)` | an icon on a 16% tint of its colour: what identifies a thing of the person's own making (a category). `TileSize::Small` beside a name in a table, `Leading` before a list row's title (small on a pointer, medium on a finger), `Medium` in a card or a grid, `Large` atop an editor |
| `Pill::new(label, color).icon(icon)` | a small label of a thing of the person's own making: its icon in its colour on a 14% tint, the label in the text colour; 1.125 rem high on a pointer, 1.25 on a finger. Read beside other text, several to a line: a record's tags ([Records](records.md), [ListRow](list.md)`::pills`) |
| `scroll_y(id, cx, content)`, `scroll_x(id, cx, row)` | a scroll area, locked to its axis for a finger |
| `Scrolls`: `.scrolls_y()`, `.scrolls_x()` | scrolling along one axis on an element laid out by the application (a list of bounded height in a popup, a strip of tabs), the axis locked |
| `list_scrollbar(holder, &list_state, cx)` | a scrollbar for the gpui `list` in `holder` (a feed too long to lay out at once); a finger scrolls without one |
| `tooltip(text)` | Material's tooltip for gpui's `.tooltip(…)`: the inverse surface, 4 dp corners, no outline, the text in the inverse colour — the same one the intents draw |
| `spinner()` | work under way, the size of a line of text |
| `Text::title \| body \| small \| mono(text)` | text in the skin's sizes; a heading and `.strong()` are Medium (500), never Semibold; `.muted()`, `.tone(t)`, `.strong()`, `.truncate()`, `.clamp(n)`, `.grow()`, `.center()` |
| `Markdown::new(id, text)` | Markdown that can be selected; `.on_link(f)`, `.on_link_menu(f)` (a right click on a link, with the point: for [`Menu::open_at`](menu.md)), `.selectable(false)`, `.inherit_size()` (the size of what holds it, not the body size), `.extensions(..)` |
| `Meter::new(fraction)` | a short bar of how far along something is |
| `fiber::chart` | gpui-kit's `BarChart`, `LineChart`, `PieChart`; paint them with `cx.colors().chart` (the series, in order) or the application's own colours. Write what a chart says beside it as well: a finger cannot hover |

There is one mapping from a role to a colour, in both skins: what differs between a desktop and a phone is the density ([Scale](scale.md)) and what a pointer can do, never the colour a role names.

| Role | Material |
|---|---|
| `text` / `muted` | on-surface / on-surface-variant |
| `surface` | surface |
| `raised` / `sunken` | surface-container (a filled card) / surface-container-low (a panel) |
| `border` | outline-variant |
| `accent` / `on_accent` | primary / on-primary |
| `hover` / `pressed` | the content colour at 8% / at 12% |
| `mine` / `on_mine` | primary-container / on-primary-container |
| `danger` / `on_danger` | error / on-error |
| `focus` | primary |
| `nav` / `nav_selected` / `nav_border` | surface-container / secondary-container / outline-variant |

## An application's own part

aiddiction's agent step (`ui/work.rs`):

```rust
let head = pressable(id, cx)
    .gap(scale.space_s)
    .px(scale.space_m)
    .min_h(scale.target)
    .on_click(move |_, window, cx| on_toggle(window, cx))
    .child(Icon::new(IconName::SquareTerminal).small().text_color(colors.muted))
    .child(Text::small(title).truncate().grow())
    .child(status_mark);
surface(Surface::Card, cx).child(head).when(open, |card| card.child(output))
```

## An application's own Markdown

Custom emoji, mentions: a plugin of `fiber::markdown` (`MarkdownPlugin`, `InlineElement`, …) finds them in the text and draws them inline. Build the `MarkdownExtensions` once and clone them into every `Markdown::extensions`: a clone keeps its revision, which lets the text keep what it parsed from one frame to the next.

## Theme and keys

- `fiber::theme`: what a settings page lets the person choose: `ThemeMode`, `Theme` (the font, changing the mode), `ThemeConfig` (a catalogue of Zed themes), `theme::name(cx)`. Colours to paint with come from `cx.colors()`, not from here.
- `fiber::keys::Escape`: for a handler around the window's content that closes what is in front even while a field has the focus.
- `AppFrame::window_options()`: the window options that go with the frame's title bar.

## Keeping to it

An application can make the rule a check. matterfast's `tests/design_system.rs` fails on any `gpui_kit::component`, `gpui_kit::base` or `gpui_kit::assets` in its sources; its `clippy.toml` names the components one by one, with what to use instead. aiddiction's `crates/aiddiction/clippy.toml` disallows gpui-kit's `h_flex`, `v_flex`, `ActiveTheme::theme`, `Button`, `Spinner`, `TextView`, `Tooltip`, `TitleBar`, `Input`, `Select` and `ListItem`, each with the intent or primitive to use instead. Keep the file in the application's crate, not at the workspace root: crates of the workspace that are gpui-kit components themselves (`diffreview-ui`) must not get it.

## Tests

`tests/ui.rs`:
- `a_fold_a_swatch_and_a_pressable_answer_a_press_in_both_skins`
- `the_colours_by_role_are_the_schemes_in_both_skins`
