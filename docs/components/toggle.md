# Toggle: on or off

`fiber::toggle` · [index](../README.md)

| | Pointer | Touch |
|---|---|---|
| in a form (committed with it) | a checkbox with its label, the description under it | a switch at the end of a row; the whole row is the target |
| `immediate(true)` (a setting that acts at once) | the label and description, a switch at the end | the same row |

Both controls are Material's and drawn by fiber itself (`toggle.rs`): gpui-kit's switch is 36 × 20 px and its size is not a setting, and its checkbox has a 4 px corner where Material's has 2.

- The **switch** is Material's 52 × 32 dp track, with a 24 dp handle in the primary colour when it is on and a 16 dp one in the outline colour when it is off. Its handle travels along the track's curve.
- The **checkbox** is 18 dp with a 2 dp corner, filled with the primary colour and a check when it is on, an outline when it is off.

## API

```rust
Toggle::new("sync", "Sync on start", self.sync)
    .description("Pull changes when the window opens")
    .immediate(true)
    .disabled(!self.signed_in)
    .on_change(move |on, _, cx| this.update(cx, |this, cx| { this.sync = on; cx.notify(); }))
```

The value is controlled: pass the current value, receive the requested one, store it, render again (Coding Guides, "prefer controlled values"). The control's element id is the toggle's id.

## Tests

`tests/ui.rs`: `a_toggle_changes_from_its_control_in_both_skins` presses the control in each skin and checks the owner's value.
