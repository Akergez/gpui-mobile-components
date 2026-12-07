//! A titled set of fields with Cancel and one commitment: "New expense —
//! Add expense".
//!
//! The fields are the owner's view (its [`crate::TextField`]s,
//! [`crate::Choice`]s, [`crate::DateField`]s, laid out as it likes), so
//! that the form keeps its state wherever it is shown. `commit` saves it and
//! answers whether it was acceptable; the form goes away only if it was.
//! The owner shows what is wrong with [`crate::TextFieldState::set_error`].
//!
//! **Pointer**: Material's basic dialog (aiddiction's `ui/forms.rs`): the
//! title, the fields, Cancel and the commitment as text buttons at its end,
//! Enter commits, Escape cancels. On a tablet the dialog moves up with the
//! keyboard.
//! **Touch**: a bottom sheet (money-manager's `open_form`): the title at
//! the top with the commitment beside it, the fields scrolling under it, the
//! whole sheet above the keyboard. The keyboard's action key in a one-line
//! field commits, as Enter does on a pointer. Back closes it.

use std::rc::Rc;

use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyView, App, Context, FocusHandle, Rems, Render, SharedString, Window, div};

use crate::command::Command;
use crate::env::{InputMode, input_mode};
use crate::insets::Insets;
use crate::kit;
use crate::scale::ActiveScale;
use crate::sheet::Sheet;

type Commit = Rc<dyn Fn(&mut Window, &mut App) -> bool>;

/// A form to open over the page.
pub struct Form {
    title: SharedString,
    fields: AnyView,
    commit_label: SharedString,
    commit: Option<Commit>,
    also: Option<Command>,
    width: Option<Rems>,
    first: Option<FocusHandle>,
}

impl Form {
    /// `fields` is the owner's view of the fields.
    pub fn new(title: impl Into<SharedString>, fields: impl Into<AnyView>) -> Self {
        Form {
            title: title.into(),
            fields: fields.into(),
            commit_label: "Save".into(),
            commit: None,
            also: None,
            width: None,
            first: None,
        }
    }

    /// The one commitment: its label ("Add expense") and what it does,
    /// answering whether the form was acceptable. Without it the form is a
    /// panel with Done.
    pub fn commit(
        mut self,
        label: impl Into<SharedString>,
        commit: impl Fn(&mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.commit_label = label.into();
        self.commit = Some(Rc::new(commit));
        self
    }

    /// A second, lesser thing to do instead of committing: "Clear status".
    /// Choosing it closes the form, then runs it.
    pub fn also(mut self, command: Command) -> Self {
        self.also = Some(command);
        self
    }

    /// How wide the dialog is on a pointer, for fields that want the room.
    /// A sheet is the window's width.
    pub fn width(mut self, width: Rems) -> Self {
        self.width = Some(width);
        self
    }

    /// What gets the focus once the form is up.
    pub fn focus(mut self, first: FocusHandle) -> Self {
        self.first = Some(first);
        self
    }

    /// Closes the form that is open: for a commitment that finishes later
    /// (a server checked over the network before it is saved), which
    /// answered `false` and closes it once it is done.
    pub fn close(window: &mut Window, cx: &mut App) {
        match input_mode(cx) {
            InputMode::Pointer => gpui_kit::component::WindowExt::close_dialog(window, cx),
            InputMode::Touch => Sheet::close(window, cx),
        }
    }

    pub fn open(self, window: &mut Window, cx: &mut App) {
        let first = self.first.clone();
        match input_mode(cx) {
            InputMode::Pointer => open_dialog(self, window, cx),
            InputMode::Touch => {
                let sheet = cx.new(|_| FormSheet { form: self });
                Sheet::open(sheet, window, cx);
            }
        }
        if let Some(first) = first {
            first.focus(window, cx);
        }
    }
}

/// The least of the window a form's fields are given, in rems, whatever the
/// window's height: a form in a window too small for it scrolls instead of
/// having nothing to show.
const BODY_LEAST: f32 = 6.;

fn open_dialog(form: Form, window: &mut Window, cx: &mut App) {
    let Form {
        title,
        fields,
        commit_label,
        commit,
        also,
        width,
        ..
    } = form;
    gpui_android_glue::back::open_dialog(window, cx, move |dialog, window, cx| {
        // A form is as tall as what it holds, up to the room there is for a
        // dialog in the window; with a keyboard up (a tablet) it keeps to the
        // top of what is left and its fields scroll inside that.
        let insets = Insets::of(window);
        let rem = window.rem_size();
        let scale = cx.scale();
        let keyboard = insets.keyboard > gpui_kit::Pixels::ZERO;
        // The title, the actions and the room between the three stay inside
        // the dialog: the fields get what is left. The footer therefore has
        // its place even when the fields are taller than the window and are
        // scrolled, instead of being pushed past the surface's edge.
        let title_room = rem * scale.control_large.0;
        let actions_room = rem * scale.control.0;
        let room = (kit::dialog_content_height(window)
            - title_room
            - actions_room
            - rem * 3.
            - insets.keyboard)
            .max(rem * BODY_LEAST);
        // The fields scroll in the area itself: the area takes the room the
        // dialog has left after the title and the actions, and gives that room
        // to the scroll rather than being overrun by its own content.
        let body = kit::dialog_body_area(fields.clone())
            .id("form-body")
            .overflow_y_scroll()
            .max_h(room)
            // Room under the last field, so that the scroll does not end in
            // the middle of a control.
            .pb_4();
        let also = also.clone().map(|command| {
            let run = command.clone();
            let destructive = command.is_destructive();
            let button = kit::dialog_secondary("form-also", cx);
            let button = if destructive { button.danger() } else { button };
            button
                .label(command.label().clone())
                .on_click(move |_, window, cx| {
                    let run = run.clone();
                    kit::close_dialog(window, cx);
                    window.defer(cx, move |window, cx| run.run(window, cx));
                })
        });
        let footer = match commit.clone() {
            Some(_) => kit::dialog_actions()
                .children(also)
                .child(
                    kit::dialog_secondary("form-cancel", cx)
                        .label("Cancel")
                        .on_click(|_, window, cx| kit::close_dialog(window, cx)),
                )
                .child(
                    kit::dialog_primary("form-commit", false, cx)
                        .label(commit_label.clone())
                        .on_click({
                            let commit = commit.clone();
                            move |_, window, cx| {
                                let ok = commit.as_ref().is_none_or(|commit| commit(window, cx));
                                if ok {
                                    kit::close_dialog(window, cx);
                                }
                            }
                        }),
                ),
            None => kit::dialog_actions().child(
                kit::dialog_primary("form-done", false, cx)
                    .label("Done")
                    .on_click(|_, window, cx| kit::close_dialog(window, cx)),
            ),
        };
        let commit = commit.clone();
        let content = kit::dialog_content(window)
            .child(kit::dialog_title(title.clone(), cx))
            .child(body)
            .child(footer);
        // The frame first, the size after it: the form's own width is the
        // caller's, and this must not put it back to a default.
        let dialog = kit::dialog("form", dialog, content, window, cx);
        let dialog = match width {
            Some(width) => dialog.w(width.to_pixels(window.rem_size())),
            None => dialog,
        };
        let dialog = match keyboard {
            true => dialog.margin_top(insets.top + rem),
            false => dialog,
        };
        dialog.on_ok(move |_, window, cx| commit.as_ref().is_none_or(|commit| commit(window, cx)))
    });
}

/// A form in a bottom sheet.
struct FormSheet {
    form: Form,
}

impl Render for FormSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let scale = cx.scale();
        let commit = self.form.commit.clone().map(|commit| {
            kit::button("form-commit", cx)
                .label(self.form.commit_label.clone())
                .primary()
                .on_click(move |_, window, cx| {
                    if commit(window, cx) {
                        Sheet::close(window, cx);
                    }
                })
        });
        let dismiss = if commit.is_some() { "Cancel" } else { "Done" };
        // Enter in a one-line field (a phone keyboard's action key) commits,
        // as it does in a pointer's dialog: the field lets it go on to here.
        let on_enter = self.form.commit.clone();
        let also = self.form.also.clone().map(|command| {
            let destructive = command.is_destructive();
            let button = crate::kit::dialog_secondary("form-also", cx);
            let button = if destructive { button.danger() } else { button };
            button
                .label(command.label().clone())
                .on_click(move |_, window, cx| {
                    let run = command.clone();
                    Sheet::close(window, cx);
                    window.defer(cx, move |window, cx| run.run(window, cx));
                })
        });
        v_flex()
            .flex_grow(1.)
            .min_h_0()
            .when_some(on_enter, |sheet, commit| {
                sheet.on_action(
                    move |action: &gpui_kit::component::input::Enter, window, cx| {
                        if !action.shift && commit(window, cx) {
                            Sheet::close(window, cx);
                        }
                    },
                )
            })
            .child(
                h_flex()
                    .flex_none()
                    .px_4()
                    .pb_3()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(scale.title)
                            .child(self.form.title.clone()),
                    )
                    .children(also)
                    .child(
                        crate::kit::dialog_secondary("form-cancel", cx)
                            .label(dismiss)
                            .on_click(|_, window, cx| Sheet::close(window, cx)),
                    )
                    .children(commit),
            )
            .child(
                div()
                    .id("form-body")
                    .flex_grow(1.)
                    .flex_shrink(1.)
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(div().px_4().py_4().child(self.form.fields.clone())),
            )
    }
}

/// The fields of a form, one under another with the skin's room between
/// them: what a form's view renders.
#[derive(IntoElement, Default)]
pub struct Fields {
    children: Vec<gpui_kit::AnyElement>,
}

impl Fields {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl gpui_kit::RenderOnce for Fields {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap(cx.scale().space_m)
            .children(self.children)
    }
}

/// A control of the owner's own in a form (a grid of categories, a row of
/// days), with a label over it as a [`crate::TextField`] has.
#[derive(IntoElement)]
pub struct Labelled {
    label: SharedString,
    control: gpui_kit::AnyElement,
}

impl Labelled {
    pub fn new(label: impl Into<SharedString>, control: impl IntoElement) -> Self {
        Labelled {
            label: label.into(),
            control: control.into_any_element(),
        }
    }
}

impl gpui_kit::RenderOnce for Labelled {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap_1()
            .child(crate::field::label(self.label, cx))
            .child(self.control)
    }
}
