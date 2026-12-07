//! Nothing to show yet, and the one thing to do about it: "Nothing needs
//! you — New chat".
//!
//! **Pointer**: a muted icon, a line and a button, centred, quiet.
//! **Touch**: Material's empty state: the icon on a large container, a title,
//! a sentence, and a tonal button.

use gpui_kit::component::{Icon, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, RenderOnce, SharedString, Window, div, rems};

use crate::command::Command;
use crate::env::Env;
use crate::palette::ActivePalette;
use crate::scale::ActiveScale;

#[derive(IntoElement)]
pub struct Empty {
    icon: Icon,
    title: SharedString,
    body: Option<SharedString>,
    action: Option<Command>,
}

impl Empty {
    pub fn new(icon: impl Into<Icon>, title: impl Into<SharedString>) -> Self {
        Empty {
            icon: icon.into(),
            title: title.into(),
            body: None,
            action: None,
        }
    }

    pub fn body(mut self, body: impl Into<SharedString>) -> Self {
        self.body = Some(body.into());
        self
    }

    pub fn action(mut self, command: Command) -> Self {
        self.action = Some(command);
        self
    }
}

impl RenderOnce for Empty {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = Env::of(window, cx);
        let scale = cx.scale();
        let palette = cx.palette();
        // Material's empty state in both skins: the icon on a 56 dp tile of
        // the high container, a title, a sentence.
        let figure = div()
            .size(rems(3.5))
            .rounded(scale.radius_fab)
            .flex()
            .items_center()
            .justify_center()
            .bg(palette.surface_high)
            .text_color(palette.on_surface_variant)
            .child(self.icon.size(rems(1.5)));
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap_3()
            .p_6()
            .child(figure)
            .child(
                div()
                    .text_size(scale.body)
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .child(self.title),
            )
            .children(self.body.map(|body| {
                div()
                    .max_w(rems(17.5))
                    .text_center()
                    .text_size(scale.small)
                    .text_color(palette.on_surface_variant)
                    .child(body)
            }))
            .children(self.action.map(|command| command.button(env, cx)))
    }
}
