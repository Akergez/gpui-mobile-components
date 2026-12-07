# Tabs: two or more views of the same page

`fiber::tabs` · [index](../README.md)

Use `Tabs` to switch *what is shown*: Expenses or Income over a table, Billable or All over a project's time.

The tab that is up is drawn as a continuation of the page's own surface: the bar behind the tabs is the low container, and the chosen tab is the page surface with its top corners rounded, so the tab and the content under it read as one sheet. The tabs that are not up are bare labels on the bar — they melt into the surface behind them.

| Pointer | Touch |
|---|---|
| the bar is the low container, 48 px; the tab that is up is the page surface with a 16 px top corner, its label in the primary colour; the others are labels in the secondary text colour, hoverable | the same, at a finger's size |

## API

```rust
Tabs::new("mode", self.mode.noun())
    .tab("expense", "Expenses")
    .tab("income", "Income")
    .on_change(move |key, _, cx| this.update(cx, |this, cx| { this.mode = key.into(); cx.notify(); }))
```

The value is controlled: the owner keeps the selected key. `on_change` is not called for the tab already up. Each tab's element id is its key.

The bar takes the width it is given and the tabs hug their labels: a strip over the content it switches, as Material draws a tab bar over a table. `.fill(true)` divides the bar between the tabs instead — a switch that spans a card.

Place the bar above content on the `surface` colour, and let the first thing under it be that surface (a card follows with its own room): the chosen tab is meant to continue into it.

## When not to use

- A value in a form, with a track around it: use [Segments](segments.md).
- Navigating between sections: use [Destinations](destinations.md).
