//! A short message that goes away by itself, with at most one action:
//! "Record deleted — Undo".
//!
//! Both skins show Material's snackbar: the inverse surface, 4 dp corners,
//! elevation 3, its one action in the inverse primary colour. A phone's sits
//! above the navigation bar and the keyboard; a desktop's sits at the bottom
//! of the window, above the status bar. One at a time — a new one replaces
//! the one shown — and gone after [`crate::Scale::notice`].
//!
//! Undo is the reason this exists: the Coding Guides ask for no confirmation
//! before a reversible action, and an Undo afterwards instead.

use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{Icon, IconName, Sizable, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Render, SharedString, Window, WindowId, div, rems};

use crate::banner::Tone;
use crate::colors::ActiveColors;
use crate::env::{InputMode, input_mode};
use crate::insets::Insets;
use crate::layers;
use crate::palette::ActivePalette;
use crate::scale::ActiveScale;

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// A message to show briefly.
#[derive(Clone)]
pub struct Notice {
    message: SharedString,
    tone: Tone,
    action: Option<(SharedString, Act)>,
}

impl Notice {
    pub fn new(message: impl Into<SharedString>) -> Self {
        Notice {
            message: message.into(),
            tone: Tone::Info,
            action: None,
        }
    }

    /// What kind of news it is. `Danger` for a failure the person should
    /// know about ("Could not reach the server"); the rest are quiet.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// A failure: `tone(Tone::Danger)`.
    pub fn error(message: impl Into<SharedString>) -> Self {
        Self::new(message).tone(Tone::Danger)
    }

    /// The one thing to do about it, such as "Undo". Choosing it puts the
    /// notice away.
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        act: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(act)));
        self
    }

    pub fn message(&self) -> &SharedString {
        &self.message
    }

    /// Shows it over `window`.
    pub fn push(self, window: &mut Window, cx: &mut App) {
        let window_id = window.window_handle().window_id();
        let life = cx.scale().notice;
        let snackbar = cx.new(|_| Snackbar {
            notice: self,
            window: window_id,
        });
        let id = snackbar.entity_id();
        layers::set_snackbar(window, snackbar, cx);
        cx.spawn(async move |cx| {
            cx.background_executor().timer(life).await;
            cx.update(|cx| layers::remove_snackbar(window_id, id, cx));
        })
        .detach();
    }
}

/// The snackbar a [`Notice`] is.
pub(crate) struct Snackbar {
    notice: Notice,
    window: WindowId,
}

impl Render for Snackbar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = cx.palette();
        let scale = cx.scale();
        let insets = Insets::of(window);
        let touch = input_mode(cx) == InputMode::Touch;
        let rem = window.rem_size();
        let danger = self.notice.tone == Tone::Danger;
        let (bg, fg, action_fg) = if danger {
            (
                palette.error_container,
                palette.on_error_container,
                palette.on_error_container,
            )
        } else {
            (
                palette.inverse_surface,
                palette.inverse_on_surface,
                palette.inverse_primary,
            )
        };
        let hover_layer = fg.opacity(0.08);
        let action_hover = action_fg.opacity(0.12);
        let (window_id, id) = (self.window, cx.entity_id());
        let action = self.notice.action.clone().map(|(label, act)| {
            div()
                .id("snackbar-action")
                .flex_none()
                .px_3()
                .h(rems(2.25))
                .rounded_full()
                .flex()
                .items_center()
                .cursor_pointer()
                .text_color(action_fg)
                .font_weight(gpui_kit::FontWeight::MEDIUM)
                .text_size(scale.label)
                .hover(move |style| style.bg(action_hover))
                .child(label)
                .on_click(move |_, window, cx| {
                    layers::remove_snackbar(window_id, id, cx);
                    act(window, cx);
                })
                .test_support()
        });
        let close = div()
            .id("snackbar-close")
            .flex_none()
            .size(if touch { rems(2.5) } else { rems(2.) })
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_color(fg.opacity(0.8))
            .hover(move |style| style.bg(hover_layer).text_color(fg))
            .child(Icon::new(IconName::Close).small())
            .on_click(move |_, _, cx| {
                layers::remove_snackbar(window_id, id, cx);
            })
            .test_support();
        let icon = match self.notice.tone {
            Tone::Info => None,
            Tone::Success => Some(
                Icon::new(IconName::CircleCheck)
                    .small()
                    .text_color(cx.colors().success),
            ),
            Tone::Warning => Some(
                Icon::new(IconName::TriangleAlert)
                    .small()
                    .text_color(cx.colors().warning),
            ),
            Tone::Danger => Some(
                Icon::new(IconName::CircleAlert)
                    .small()
                    .text_color(palette.error),
            ),
        };
        // A phone's sits above the navigation bar and the keyboard; a
        // desktop's above its status bar, centred and constrained cleanly.
        let bottom = if touch {
            insets.typing() + scale.navigation_bar.to_pixels(rem) + scale.space_s.to_pixels(rem)
        } else {
            scale.status_bar.to_pixels(rem) + scale.space_m.to_pixels(rem)
        };
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(bottom)
            .px_4()
            .flex()
            .justify_center()
            .child(
                h_flex()
                    .id("snackbar")
                    .occlude()
                    .w_full()
                    .max_w(rems(32.))
                    .min_h(rems(3.))
                    .pl_4()
                    .pr_2()
                    .py_2()
                    .items_center()
                    .rounded(scale.radius_field)
                    .bg(bg)
                    .text_color(fg)
                    .text_size(if touch { scale.small } else { scale.body })
                    .line_height(rems(1.25))
                    .shadow_lg()
                    .gap_3()
                    .children(icon.map(|icon| div().flex_none().flex().items_center().child(icon)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .py_0p5()
                            .child(self.notice.message.clone()),
                    )
                    .children(action)
                    .child(close)
                    .test_support(),
            )
    }
}
