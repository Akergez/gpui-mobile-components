# Segments: two to four exclusive modes

`fiber::segments` · [index](../README.md)

Use `Segments` for choices like Expenses or Income, Day or Week, Mentions or Saved.

| Pointer | Touch |
|---|---|
| Material's segmented button: the segments are pills inside an outlined pill as tall as a control, the chosen one in the secondary container | the same shape at a finger's size: a pill-shaped tonal track as tall as a control, the chosen segment a pill of the secondary container inside it, concentric with the track (the primary is left to the page's one primary action) |

| Pointer | Touch |
|---|---|
| ![](../images/desktop-input.png) | ![](../images/phone-input.png) |

## API

```rust
Segments::new("kind", self.kind.clone())
    .segment("expense", "Expenses")
    .segment_with_icon("income", "Income", IconName::ArrowDown)
    .on_change(move |key, _, cx| this.update(cx, |this, cx| { this.kind = key.clone(); cx.notify(); }))
```

The value is controlled: the owner keeps the selected key. `on_change` is not called for the segment already on. Each segment's element id is its key.

On a finger the group takes the width it is given and divides it among its segments: a switch that spans its page or card. `.fill(false)` makes it hug its segments instead, for a row where it stands beside something else (a card's title): a full width would leave the rest of the row nothing, and its text would break a letter to a line.

On a finger a group that fills its width is a cached view, reused while its page scrolls (when it is not inside the scrolling content) and drawn again when a label, the choice or the colours change; `on_change` is always the latest.

## When not to use

- More than four options, or options that are not all visible at once: use [Choice](choice.md).
- Navigating between sections: use [Destinations](destinations.md).
