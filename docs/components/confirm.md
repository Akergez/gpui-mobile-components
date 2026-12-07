# Confirm: a question before something that cannot be undone

`fiber::confirm` · [index](../README.md)

Use `Confirm` for leaving a channel, archiving it, removing a member, or deleting an account. Both skins open Material's basic dialog through `gpui_android_glue::back::open_dialog`, so the phone's back closes it: `surface-container-high`, 28 dp corners, no outline, 24 dp of room, and no "×" in the corner — a dialog is answered or dismissed, never closed. The title is headline-small, the body body-medium, and the actions are text buttons at its end: Cancel, then the confirming command, which names the action ("Leave channel"). Enter confirms through the dialog's `on_ok` — except a destructive command, which is never the Enter default: Enter cancels it, and only its own button confirms.

![](../images/desktop-confirm.png)

## API

```rust
Confirm::new("leave", "Leave #design-crit?")
    .body("You will stop getting its messages. A private channel can only be rejoined by invitation.")
    .confirm(Command::new("leave-yes", "Leave channel").destructive().on_trigger(leave))
    .open(window, cx);
```

The confirming command runs after the dialog has closed and the focus is back, so an action it dispatches reaches the page. The actions are plain text buttons, not gpui-kit's `DialogAction` and `DialogClose`: those wrappers fill the width of what holds them, which would spread a dialog's actions across its whole width.

## Rules

- **Name the action.** The button says "Leave channel", never "OK". The title is the question.
- **A destructive confirmation uses the error colour**: its text button is in `error`, as Material's destructive action is. Escape cancels.
- **A question with several answers that should not stop the page** (permission requests, a bot's buttons) is an [Ask](ask.md).
- **Do not ask about what can be undone.** Do it, and offer "Undo" in a [Notice](notice.md). The Coding Guides list "confirmation dialogs for reversible, low-risk actions" as a failure mode.

## Replaces

matterfast `dialogs/confirm.rs`, `confirm_leave.rs`, `confirm_archive.rs`, `confirm_remove_member.rs`.
