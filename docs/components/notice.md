# Notice: a short message, with Undo

`fiber::notice` · [index](../README.md)

A notice is a short message that goes away by itself, with at most one action, such as "Record deleted — Undo". Both skins show Material's snackbar: the inverse surface, `radius_field` corners, elevation 3, its one action in `inverse-primary`.

| Pointer | Touch |
|---|---|
| the snackbar centred at the bottom of the window, above the status bar, at most 28 rem wide; one at a time, a new one replaces the one shown; gone after `Scale::notice` (6 s) | the snackbar above the navigation bar and the keyboard; one at a time, a new one replaces the one shown; gone after `Scale::notice` (4 s) |

| Pointer | Touch |
|---|---|
| ![](../images/desktop-feedback.png) | ![](../images/phone-feedback.png) |

## API

```rust
Notice::new("Record deleted")
    .action("Undo", move |window, cx| restore(record, window, cx))
    .push(window, cx);
```

Choosing the action puts the notice away, then runs it.

```rust
Notice::error("Could not reach the server").push(window, cx);   // tone(Tone::Danger)
Notice::new("Saved").tone(Tone::Success).push(window, cx);
```

The tone adds an icon in the tone's colour beside the message (the snackbar itself stays on the inverse surface). Keep it `Info` unless the news is a failure or a warning.

| Pointer | Touch |
|---|---|
| ![](../images/desktop-error.png) | ![](../images/phone-error.png) |

## When to use

- After a reversible action: delete, archive, move. Offer Undo instead of asking first.
- To confirm something that happened out of sight: "Saved for later", "Link copied".
- **Not** for a standing state, such as offline or a call in progress. That is a [Banner](banner.md).
- **Not** for errors the person has to act on in a form. Those go under the field ([TextField](text-field.md)).

## Built on

The crate's own snackbar layer, drawn by the window's [AppFrame](app-frame.md) in either skin. gpui-kit's `Notification` is not used at all: its frame and its stacking are not Material's, and neither its size nor its corner is a setting.
