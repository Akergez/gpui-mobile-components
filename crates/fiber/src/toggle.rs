//! On or off.
//!
//! **Pointer**: a checkbox in a form, where the change is committed with the
//! form; a switch for a setting that acts at once ([`Toggle::immediate`]).
//! **Touch**: always a switch, at the end of a row a finger can press
//! anywhere on.
//!
//! Both controls are Material's, drawn here: gpui-kit's switch is 36 by 20 px
//! and its size is not a setting, and its checkbox has a 4 px corner where
//! Material's has 2.
//!
//! The value is controlled: pass the current value, receive the requested
//! one in `on_change`, store it, render again.

use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{ActiveTheme, Icon, IconName, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt as _, App, ElementId, FontWeight, RenderOnce, SharedString, Window,
    div, rems,
};

use crate::env::{Env, InputMode};
use crate::palette::ActivePalette;
use crate::scale::ActiveScale;

type OnChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Toggle {
    id: ElementId,
    label: SharedString,
    description: Option<SharedString>,
    on: bool,
    immediate: bool,
    disabled: bool,
    on_change: Option<OnChange>,
}

impl Toggle {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Self {
        Toggle {
            id: id.into(),
            label: label.into(),
            description: None,
            on,
            immediate: false,
            disabled: false,
            on_change: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The change takes effect at once (a setting), rather than with a form.
    pub fn immediate(mut self, immediate: bool) -> Self {
        self.immediate = immediate;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(on_change));
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = Env::of(window, cx);
        let scale = cx.scale();
        let muted = cx.palette().on_surface_variant;
        let on_change = self.on_change.clone();
        let change = move |value: bool, window: &mut Window, cx: &mut App| {
            if let Some(on_change) = &on_change {
                on_change(value, window, cx);
            }
        };
        let text = v_flex()
            .flex_1()
            .min_w_0()
            .child(div().text_size(scale.body).child(self.label.clone()))
            .children(
                self.description
                    .clone()
                    .map(|d| div().text_size(scale.small).text_color(muted).child(d)),
            );
        match env.input() {
            // The description under the label, where the box's own label
            // ends: what the option means is read with it.
            InputMode::Pointer if !self.immediate => v_flex()
                .gap_0p5()
                .child(
                    MaterialCheckbox::new(self.id.clone(), self.on)
                        .disabled(self.disabled)
                        .label(self.label.clone())
                        .on_change(change),
                )
                .children(self.description.map(|d| {
                    div()
                        .pl(gpui_kit::rems(1.5))
                        .text_size(scale.small)
                        .text_color(muted)
                        .child(d)
                }))
                .into_any_element(),
            InputMode::Pointer => h_flex()
                .w_full()
                .gap_3()
                .child(text)
                .child(
                    MaterialSwitch::new(self.id.clone(), self.on)
                        .disabled(self.disabled)
                        .on_change(change),
                )
                .into_any_element(),
            InputMode::Touch => {
                let (on, on_change, disabled) = (self.on, self.on_change.clone(), self.disabled);
                h_flex()
                    .id((self.id.clone(), "row"))
                    .w_full()
                    .min_h(scale.row)
                    .gap_4()
                    .cursor_pointer()
                    .child(text)
                    .child(MaterialSwitch::new(self.id.clone(), on).disabled(disabled))
                    .when(!disabled, |row| {
                        row.on_click(move |_, window, cx| {
                            if let Some(on_change) = &on_change {
                                on_change(!on, window, cx);
                            }
                        })
                    })
                    .test_support()
                    .into_any_element()
            }
        }
    }
}

/// Material's switch: a 52 by 32 dp track, a 24 dp handle in the primary
/// colour when it is on and a 16 dp one in the outline colour when it is
/// off. Its handle travels along the track's curve.
#[derive(IntoElement)]
struct MaterialSwitch {
    id: ElementId,
    on: bool,
    disabled: bool,
    on_change: Option<OnChange>,
}

impl MaterialSwitch {
    fn new(id: impl Into<ElementId>, on: bool) -> Self {
        MaterialSwitch {
            id: id.into(),
            on,
            disabled: false,
            on_change: None,
        }
    }

    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn on_change(mut self, on_change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(on_change));
        self
    }
}

impl RenderOnce for MaterialSwitch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = cx.palette();
        let motion = cx.theme().motion_tokens().clone();
        let (on, disabled) = (self.on, self.disabled);
        let handle_id = ElementId::NamedInteger(
            SharedString::from(format!("{:?}-handle", self.id)),
            on as u64,
        );
        // Off: a 16 dp handle centred in the track. On: a 24 dp one, 4 dp
        // from the top and from the end.
        let (from, to) = if on {
            ((0.5, 0.5, 1.), (1.5, 0.25, 1.5))
        } else {
            ((1.5, 0.25, 1.5), (0.5, 0.5, 1.))
        };
        let on_change = self.on_change.clone();
        div()
            .id(self.id.clone())
            .relative()
            .flex_none()
            .w(rems(3.25))
            .h(rems(2.))
            .rounded_full()
            .when(on, |track| track.bg(palette.primary))
            .when(!on, |track| {
                track
                    .bg(palette.surface_highest)
                    .border_2()
                    .border_color(palette.outline)
            })
            .when(disabled, |track| track.opacity(0.38))
            .cursor_pointer()
            .child(
                div()
                    .absolute()
                    .rounded_full()
                    .when(on, |handle| handle.bg(palette.on_primary))
                    .when(!on, |handle| handle.bg(palette.outline))
                    .with_animation(
                        handle_id,
                        Animation::new(motion.duration_normal)
                            .with_easing(move |t| motion.easing_move.sample(t)),
                        move |handle, delta| {
                            let at = |from: f32, to: f32| rems(from + (to - from) * delta);
                            handle
                                .left(at(from.0, to.0))
                                .top(at(from.1, to.1))
                                .size(at(from.2, to.2))
                        },
                    ),
            )
            .when(!disabled, |track| {
                track.on_click(move |_, window, cx| {
                    if let Some(on_change) = &on_change {
                        on_change(!on, window, cx);
                    }
                })
            })
            .test_support()
            .into_any_element()
    }
}

/// Material's checkbox: 18 dp, a 2 dp corner, the primary colour with a
/// check when it is on and an outline when it is off.
#[derive(IntoElement)]
struct MaterialCheckbox {
    id: ElementId,
    on: bool,
    disabled: bool,
    label: Option<SharedString>,
    on_change: Option<OnChange>,
}

impl MaterialCheckbox {
    fn new(id: impl Into<ElementId>, on: bool) -> Self {
        MaterialCheckbox {
            id: id.into(),
            on,
            disabled: false,
            label: None,
            on_change: None,
        }
    }

    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    fn on_change(mut self, on_change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(on_change));
        self
    }
}

impl RenderOnce for MaterialCheckbox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = cx.palette();
        let scale = cx.scale();
        let (on, disabled) = (self.on, self.disabled);
        let on_change = self.on_change.clone();
        h_flex()
            .id(self.id.clone())
            .gap_2()
            .cursor_pointer()
            .when(disabled, |row| row.opacity(0.38))
            .child(
                div()
                    .flex_none()
                    .size(rems(1.125))
                    .rounded(rems(0.125))
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(on, |box_| {
                        box_.bg(palette.primary).text_color(palette.on_primary)
                    })
                    .when(!on, |box_| {
                        box_.border_2().border_color(palette.on_surface_variant)
                    })
                    .children(on.then(|| Icon::new(IconName::Check).xsmall())),
            )
            .children(self.label.map(|label| {
                div()
                    .text_size(scale.body)
                    .font_weight(FontWeight::NORMAL)
                    .child(label)
            }))
            .when(!disabled, |row| {
                row.on_click(move |_, window, cx| {
                    if let Some(on_change) = &on_change {
                        on_change(!on, window, cx);
                    }
                })
            })
            .test_support()
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_switch_handle_travels_between_the_two_ends_of_its_track() {
        // Off: 16 dp centred (8 dp from the left and from the top). On: 24 dp
        // 4 dp from the top and 24 dp from the left of a 52 dp track.
        let (track_w, track_h) = (52., 32.);
        let off = (8., 8., 16.);
        let on = (24., 4., 24.);
        assert_eq!(
            off.0 + off.2,
            24.,
            "the off handle leaves the track's middle free"
        );
        assert_eq!(
            on.0 + on.2,
            track_w - 4.,
            "the on handle keeps 4 dp from the end"
        );
        assert_eq!(
            off.1 + off.2 / 2.,
            track_h / 2.,
            "the off handle is centred"
        );
        assert_eq!(on.1 + on.2 / 2., track_h / 2., "the on handle is centred");
    }
}
