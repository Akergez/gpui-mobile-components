# ButtonGroup: related actions strung together

`fiber::button_group` · [index](../README.md)

Use `ButtonGroup` for the actions that belong to one instrument: the account the page is about, the transfer into it, sync, settings. They read as one row of tonal segments rather than as buttons that happen to be near each other.

Material's standard button group: segments at the skin's control height — 15% denser than Material's 40 px on a desktop, 48 dp under a finger — 12 dp apart (`StandardButtonGroupSmallTokens.BetweenSpace` in the toolkit's tokens), the icon ones as wide as they are tall. A **split button** is the group's connected case: one tonal pill, its leading half running the command, a 1 by 20 dp divider at 30% of the label colour, and the caret's square opening the menu of the rest.

| Pointer | Touch |
|---|---|
| tonal segments at 40 px, 12 px apart; labels with their icons where there is room, icons alone in a narrow window; a split button is one pill with the divider inside | the same at 48 dp, a finger's target |

## API

```rust
ButtonGroup::new("page-actions")
    .menu(self.account_menu(cx))                        // [◉] the accounts, a choice
    .command(Command::new("transfer", "New transfer").icon(Lucide::ArrowLeftRight).action(NewTransfer))
    .icon(Command::new("sync", "Sync").icon(Lucide::RefreshCw).action(SyncNow))
    .icon(Command::new("settings", "Settings").icon(Lucide::Settings).action(OpenSettings))
    .split(export_menu)                                 // [Export |▾]: run, or choose
    .menu(more)                                         // [⋯] with the rarer commands
```

- `command(command)` — a segment with the command's label (and icon). It runs the command where a button would.
- `icon(command)` — the command's icon alone, its label in the tooltip.
- `split(menu)` — a [Menu](menu.md) as a split button: its command's button runs the command, and a caret opens the menu. The command must carry its own work (an action or a trigger); a menu that is only a choice is `menu()` instead, whose one segment opens it. `Menu::button_action` gives a choice's menu such a leading command.
- `menu(menu)` — a menu behind its button's icon, for the commands that do not deserve a segment of their own. On a wide window it shows the command's label too.

A narrow window shows the segments that have an icon as icons, labels only for the rest: the instruments stay, the words go. An icon-only segment is a square of the skin's height, so a group never becomes a row of ovals.

Every segment is a real `Button`: it takes the Tab stop, the focus ring, Enter and Space, its disabled state and its accessibility name (an icon-only segment is named by its label and shows it, with the command's key binding, in the tooltip). A split button's caret is a button of its own, named "More options".

The group is not the page's primary action: that one is a single filled [`Command`](command.md) — the rail's `New expense`, the page's button — because Material gives a group the tonal container and the primary the primary one.
