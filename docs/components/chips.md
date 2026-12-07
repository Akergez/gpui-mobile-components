# Chips: what a view is narrowed to

`fiber::chips` · [index](../README.md)

Filter chips say which of several things a view shows: the categories a chart is of, the labels a list keeps. Any number can be on at once; "All" stands for none chosen.

| Pointer | Touch |
|---|---|
| Material 3 filter chips, 32 dp, `radius_chip` corners, outlined; the ones on are the secondary container with a check; the hover layer under a pointer | the same chips; the ones on are the secondary container with a check |

## API

```rust
shares.iter().fold(Chips::new("bars").all("All"), |chips, share| {
    chips.chip(share.key(), share.name.clone(), chosen.contains(&share.id)).dot(share.color)
})
.on_toggle(move |key, _, cx| match key {
    Some(key) => toggle(key, cx),   // a chip
    None => clear(cx),              // "All"
})
```

- Controlled: the owner keeps which chips are on and is told which was pressed.
- `.dot(color)` gives the chip just added a dot of its thing's colour. While some chips are on, the dots of the others fade, so the chosen ones stand out on the chart too.
- `.icon(icon, color)` gives it its thing's icon in that colour instead: a tag, drawn as it is on a record. A chip that is on shows the check in its place, in either skin.
- The row wraps onto more rows as needed.
- Each chip's element id is `(id, key)`, and "All"'s is `(id, "all")`.

## When not to use

- Exactly one of two to four modes: use [Segments](segments.md).
- One of a long list: use [Choice](choice.md).

## Used by

money-manager's charts: the categories the monthly bars and the running total are each of; its record form: the tags a record carries, any number of them.

## Tests

`tests/ui.rs`: `a_chip_is_told_by_its_key_and_all_as_none_in_both_skins`.
