# DateField: a date, typed or picked

`fiber::date_field` · [index](../README.md)

The field is a line of text first (money-manager's `date_field.rs`). A date is four or eight key presses, a calendar a dozen taps. The calendar is one button away for when the day of the week is what is known. The two are one value: typing a date moves the calendar to it, and picking a day writes it into the field.

Accepted forms (short ones are read against the field's date, or today):

| Typed | Read as |
|---|---|
| `2026-10-12` | 12 October 2026 |
| `12.10.2026`, `12/10/2026`, `12.10.26` | 12 October 2026 |
| `4.10` | 4 October, this year |
| `7` | the 7th of this month |

| Pointer | Touch |
|---|---|
| the field is Material's outlined box, with the calendar button inside it as Material's trailing icon; the calendar itself (gpui-kit `Calendar`) opens in a popup over the form rather than inside it | the same box, the calendar button at the field's end; the calendar opens in a [sheet](sheet.md); picking a day closes it; the field's keyboard is digits |

![](../images/phone-input.png)

## API

```rust
let date = cx.new(|cx| DateFieldState::new(Some(record.date), window, cx));
cx.subscribe(&date, |this, _, DateFieldEvent::Change(day), cx| this.date_changed(*day, cx));

DateField::new(&self.date).label("Date")
date.update(cx, |d, cx| d.set_date(day, window, cx));   // from the owner, without an event
date.read(cx).date();                                    // Option<NaiveDate>
```

An event is emitted only when a whole date is typed or picked, and only when it differs from the current one. While what is typed is not a date, `date()` is `None`: a form asking for one says so instead of saving the date there was before. `focus(window, cx)` puts the keyboard in the field. `toggle_calendar(window, cx)` opens the calendar if it is shut and shuts it if it is open: a popup on a pointer, a sheet under a finger.

The field itself is the same Material outlined box every field of the system is drawn in ([TextField](text-field.md)), with gpui-kit's `Input` inside it without a box of its own. The pointer's popup is Material's popover surface — the container colour, 4 dp corners — not the toolkit's frame.

## Tests

`date_field::tests` covers the full and short forms, two-digit years, impossible dates (`31.02`) and words. `tests/ui.rs`: `a_date_field_has_no_date_while_what_is_typed_is_not_one`.
