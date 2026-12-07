//! A question before something that cannot be undone: leave a channel,
//! remove a member, delete an account.
//!
//! Both skins open Material's basic dialog through
//! `gpui_android_glue::back::open_dialog`, so that a phone's back closes it:
//! the high container, 28 dp corners, a headline-small title, and its actions
//! as text buttons at its end. The confirming button names the action ("Leave
//! channel"), never "OK", and a destructive one is never the Enter default:
//! Enter cancels it.
//!
//! For what can be undone, do not ask: do it and offer
//! [`crate::Notice::action`] "Undo" (Coding Guides, "no confirmation dialogs
//! for reversible, low-risk actions").

use gpui_kit::prelude::*;
use gpui_kit::{App, ElementId, SharedString, Window};

use crate::command::Command;
use crate::kit;

/// A question with a confirming command and Cancel.
#[derive(Clone)]
pub struct Confirm {
    id: ElementId,
    title: SharedString,
    body: Option<SharedString>,
    confirm: Option<Command>,
    cancel: SharedString,
}

impl Confirm {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Confirm {
            id: id.into(),
            title: title.into(),
            body: None,
            confirm: None,
            cancel: "Cancel".into(),
        }
    }

    /// What will happen, in a sentence or two.
    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// The command confirming runs. Mark it destructive when it destroys.
    pub fn confirm(mut self, command: Command) -> Self {
        self.confirm = Some(command);
        self
    }

    pub fn cancel_label(mut self, label: impl Into<SharedString>) -> Self {
        self.cancel = label.into();
        self
    }

    pub fn open(self, window: &mut Window, cx: &mut App) {
        gpui_android_glue::back::open_dialog(window, cx, move |dialog, window, cx| {
            let confirm = self.confirm.clone();
            let (label, destructive) = confirm
                .as_ref()
                .map(|c| (c.label().clone(), c.is_destructive()))
                .unwrap_or_else(|| ("OK".into(), false));
            let run = confirm.clone();
            let pressed = run.clone();
            let ok = kit::dialog_primary((self.id.clone(), "confirm"), destructive, cx)
                .label(label)
                .on_click(move |_, window, cx| {
                    if let Some(command) = pressed.clone() {
                        kit::close_dialog(window, cx);
                        window.defer(cx, move |window, cx| command.run(window, cx));
                    }
                });
            let cancel = kit::dialog_secondary((self.id.clone(), "cancel"), cx)
                .label(self.cancel.clone())
                .on_click(|_, window, cx| kit::close_dialog(window, cx));
            let content = kit::dialog_content(window)
                .child(kit::dialog_title(self.title.clone(), cx))
                .children(self.body.clone().map(|body| kit::dialog_body(body, cx)))
                .child(kit::dialog_actions().child(cancel).child(ok));
            kit::dialog(self.id.clone(), dialog, content, window, cx).on_ok(move |_, window, cx| {
                // A destructive action is never the Enter default: Enter
                // cancels it, and only its own button confirms.
                if destructive {
                    return true;
                }
                if let Some(command) = &run {
                    let command = command.clone();
                    window.defer(cx, move |window, cx| command.run(window, cx));
                }
                true
            })
        });
    }
}
