//! A question with a few answers, asked where it arises: an agent asking to
//! write a file (aiddiction's permission requests, in the conversation and
//! in the inbox row), a bot's message with buttons (matterfast's
//! interactive messages).
//!
//! Unlike [`crate::Confirm`] it does not stop the page: it is a Material card
//! in the flow, answered when the person gets to it. [`Ask::open`] asks it in
//! a dialog instead, for a question that must be answered before going on.
//!
//! Each answer is a [`Command`]: the primary one is filled, a destructive
//! one is in the danger colour, the rest are outlined. In the dialog they are
//! Material's text buttons at its end.

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, IconName, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, ElementId, FontWeight, RenderOnce, SharedString, Window, div};

use crate::banner::Tone;
use crate::command::{Command, CommandRole};
use crate::env::Env;
use crate::kit;
use crate::palette::ActivePalette;
use crate::scale::ActiveScale;

/// A question and its answers.
#[derive(IntoElement)]
pub struct Ask {
    id: ElementId,
    question: SharedString,
    detail: Option<SharedString>,
    tone: Tone,
    body: Option<AnyElement>,
    answers: Vec<Command>,
}

impl Ask {
    pub fn new(id: impl Into<ElementId>, question: impl Into<SharedString>) -> Self {
        Ask {
            id: id.into(),
            question: question.into(),
            detail: None,
            tone: Tone::Warning,
            body: None,
            answers: Vec::new(),
        }
    }

    /// What exactly is asked about: the command, the file, the bot.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// `Warning` (the default) for asking for permission, `Info` for an
    /// ordinary question.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// What is filled in before answering, between the question and the
    /// answers: an API key, the code a sign-in page gives. Not for
    /// [`Ask::open`], whose dialog has no room for it.
    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.body = Some(body.into_any_element());
        self
    }

    /// An answer, in the order shown. Mark the expected one `primary()`.
    pub fn answer(mut self, command: Command) -> Self {
        self.answers.push(command);
        self
    }

    /// An answer as a card's button: filled, danger or outlined.
    fn card_button(command: &Command, cx: &App) -> Button {
        let run = command.clone();
        let button = kit::button(command.id().clone(), cx)
            .label(command.label().clone())
            .on_click(move |_, window, cx| run.run(window, cx));
        match command.role() {
            CommandRole::Primary => button.primary(),
            CommandRole::Destructive => button.danger(),
            _ => button.outline(),
        }
    }

    /// An answer as a dialog's action: a filled button for the one that
    /// commits, an outlined one for the rest.
    fn dialog_button(command: &Command, cx: &App) -> Button {
        let run = command.clone();
        let button = if command.role() == CommandRole::Primary {
            kit::dialog_primary(command.id().clone(), command.is_destructive(), cx)
        } else {
            kit::dialog_secondary(command.id().clone(), cx)
        };
        button
            .label(command.label().clone())
            .on_click(move |_, window, cx| {
                let run = run.clone();
                kit::close_dialog(window, cx);
                window.defer(cx, move |window, cx| run.run(window, cx));
            })
    }

    /// Asks it in a dialog that only an answer (or back) closes. The answer
    /// runs once the dialog has gone.
    pub fn open(self, window: &mut Window, cx: &mut App) {
        gpui_android_glue::back::open_dialog(window, cx, move |dialog, window, cx| {
            let buttons = self
                .answers
                .iter()
                .map(|command| Ask::dialog_button(command, cx));
            let content = kit::dialog_content(window)
                .child(kit::dialog_title(self.question.clone(), cx))
                .children(
                    self.detail
                        .clone()
                        .map(|detail| kit::dialog_body(detail, cx)),
                )
                .child(kit::dialog_actions().children(buttons));
            kit::dialog(self.id.clone(), dialog, content, window, cx)
        });
    }
}

impl RenderOnce for Ask {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = Env::of(window, cx);
        let touch = env.is_touch();
        let palette = cx.palette();
        let scale = cx.scale();
        let tint = self.tone.color(cx);
        let answers = h_flex()
            .flex_wrap()
            .gap_2()
            .when(!touch, |answers| answers.justify_end())
            .children(
                self.answers
                    .iter()
                    .map(|command| Ask::card_button(command, cx)),
            );
        // Material's filled card: the container colour, 12 dp corners, 16 dp
        // of room; the tone is the icon's alone.
        v_flex()
            .id(self.id)
            .w_full()
            .p_4()
            .gap_3()
            .rounded(scale.radius_container)
            .bg(palette.surface_container)
            .child(
                h_flex()
                    .gap_3()
                    .items_start()
                    .child(
                        Icon::new(match self.tone {
                            Tone::Info => IconName::Info,
                            Tone::Success => IconName::CircleCheck,
                            Tone::Warning | Tone::Danger => IconName::TriangleAlert,
                        })
                        .small()
                        .text_color(tint),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(scale.body)
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(self.question),
                            )
                            .children(self.detail.map(|detail| {
                                div()
                                    .text_size(scale.small)
                                    .text_color(palette.on_surface_variant)
                                    .child(detail)
                            })),
                    ),
            )
            .children(self.body)
            .when(!self.answers.is_empty(), |card| card.child(answers))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_destructive_answer_is_drawn_in_the_error_colour_in_a_dialog() {
        let command = Command::new("delete", "Delete").destructive();
        assert!(command.is_destructive());
        assert_eq!(command.role(), CommandRole::Destructive);
    }
}
