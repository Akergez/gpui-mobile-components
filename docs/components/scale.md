# Scale: the lengths and durations of a skin

`fiber::scale` · [index](../README.md)

`Scale` holds how tall a control is, how round a sheet is, and how long a page takes to come in. `init` installs it as a global for the input mode, and intents read it with `cx.scale()`.

Both skins are Material 3; what differs is the density the input asks for. The **pointer** scale is Material at desktop density: controls of 32, 36 and 40 px, rows of 44 and 56 px, an app bar of 64 px, a title bar of 44 px and a status bar of 28 px. The **touch** scale is Material at phone density: 40 dp buttons, 48 dp targets, 56 and 72 dp rows.

Every length is in rems, so both skins follow the theme's base font, which is the application's zoom (Coding Guides, "Base font is the application zoom control"). gpui-kit's theme cannot store an application's own scales (`apply_semantic_tokens` keeps no custom spacing or elevation), so the scale is this crate's global.

| Token | Pointer (desktop Material) | Touch (phone Material, 16 px/rem) |
|---|---|---|
| `control` (button height) | 2.25 rem (36 px) | 2.5 rem (40 dp) |
| `control_small` / `control_large` | 2 / 2.5 rem (32 / 40 px) | 2.5 / 2.5 rem (40 dp) |
| `target` (least pressable) | 2 rem (32 px) | 3 rem (48 dp) |
| `row` / `row_two_line` | 2.75 / 3.5 rem (44 / 56 px) | 3.5 / 4.5 rem (56 / 72 dp) |
| `bar` (page bar) | 4 rem (64 px) | 4 rem (64 dp) |
| `field` (text field) | 2.75 rem (44 px) | 3.5 rem (56 dp) |
| `title_bar` / `status_bar` | 2.75 / 1.75 rem (44 / 28 px) | 0 / 0: a phone has the system's bars |
| `navigation_bar` | 5 rem | 5 rem (80 dp) |
| `rail` / `sidebar` | 5 / 20 rem (80 / 320 px) | 5 / 17.5 rem |
| `fab` / `fab_small` | 3.5 / 2.5 rem | 3.5 / 2.5 rem (56 / 40 dp) |
| `title` / `title_root` | 1.375 / 1.5 rem (22 / 24 px) | 1.375 / 1.5 rem |
| `body` / `small` / `label` | 0.875 / 0.75 / 0.875 rem (14 / 12 / 14 px) | 1 / 0.875 / 0.875 rem (16 dp body) |
| `space_xs` / `space_s` / `space_m` / `space_l` / `space_xl` | 0.25 / 0.5 / 0.75 / 1 / 1.5 rem | 0.25 / 0.5 / 1 / 1.5 / 2 rem |
| `page` (transition) | 250 ms | 300 ms |
| `sheet_open` / `sheet_close` / `settle` | 300 / 200 / 200 ms | 300 / 200 / 200 ms |
| `notice` (lifetime) | 6 s | 4 s |

## Corners

Corners come from the Material shape scale and are **the same in both skins**: what differs between a desktop and a phone is the density, never the roundness.

| Token | Value | What it rounds |
|---|---|---|
| `radius_field` | 0.25 rem (4 dp) | fields, menus, snackbars, tooltips, code |
| `radius_chip` | 0.5 rem (8 dp) | chips, table rows |
| `radius_container` | 0.75 rem (12 dp) | cards, list rows, panels |
| `radius_fab` | 1 rem (16 dp) | the FAB, icon tiles |
| `radius_sheet` | 1.75 rem (28 dp) | dialogs, sheets |

There is no `radius_control`: what is a pill (a button, a segment, a switch, the indicator of a destination) is drawn with `rounded_full()`, not with a length from here.

## API

```rust
use fiber::ActiveScale as _;
let scale = cx.scale();
div().h(scale.row).text_size(scale.body)
Scale::pointer(); Scale::touch(); Scale::for_input(InputMode::Touch);
```

## Rules

- Do not write `px(...)` in an application for a control's geometry. Take it from the scale or from the gpui-kit rem helpers.
- A length in pixels is right only for a physical boundary, such as the system's insets.

## Tests

`scale::tests` checks that a touch target is at least 48 dp and larger than a pointer's; that a pointer control is at least 32 px and never larger than a finger's; that both skins share the Material shape scale (4, 8, 12, 16 and 28 dp); that a finger has a 56 dp field and a pointer a 44 px one; and that a desktop has a title bar and a status bar and a phone has neither.
