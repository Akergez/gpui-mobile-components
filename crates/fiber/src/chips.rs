//! Filter chips: which of several things a view is narrowed to, any number
//! of them at once, "All" for none. The categories a chart is of, the
//! labels a list shows.
//!
//! Material 3 filter chips in both skins: 32 dp high, 8 dp corners, the
//! container colour and a check on the ones that are on, an outline on the
//! ones that are not.
//!
//! Controlled: the owner keeps which are on and is told which was pressed.
//! A chip may carry a dot of its thing's colour, faded while others are
//! chosen and it is not, or its icon in that colour.

use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{Icon, IconName, Sizable, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, ElementId, FontWeight, Hsla, RenderOnce, SharedString, Window, div, rems};

use crate::palette::ActivePalette;
use crate::scale::ActiveScale;

type OnToggle = Rc<dyn Fn(Option<&SharedString>, &mut Window, &mut App)>;

struct Chip {
    key: SharedString,
    label: SharedString,
    on: bool,
    dot: Option<Hsla>,
    icon: Option<(Icon, Hsla)>,
}

/// A row of filter chips, wrapping onto more rows as needed.
#[derive(IntoElement)]
pub struct Chips {
    id: ElementId,
    all: Option<SharedString>,
    chips: Vec<Chip>,
    on_toggle: Option<OnToggle>,
}

impl Chips {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Chips {
            id: id.into(),
            all: None,
            chips: Vec::new(),
            on_toggle: None,
        }
    }

    /// A first chip that stands for none chosen, which is on while none is:
    /// "All". Pressing it is told as `None`.
    pub fn all(mut self, label: impl Into<SharedString>) -> Self {
        self.all = Some(label.into());
        self
    }

    pub fn chip(
        mut self,
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        on: bool,
    ) -> Self {
        self.chips.push(Chip {
            key: key.into(),
            label: label.into(),
            on,
            dot: None,
            icon: None,
        });
        self
    }

    /// The chip just added carries a dot of `color`.
    pub fn dot(mut self, color: Hsla) -> Self {
        if let Some(chip) = self.chips.last_mut() {
            chip.dot = Some(color);
        }
        self
    }

    /// The chip just added carries `icon` in `color`, in place of a dot: a
    /// tag to put on a record, drawn as it is drawn on the record.
    pub fn icon(mut self, icon: impl Into<Icon>, color: Hsla) -> Self {
        if let Some(chip) = self.chips.last_mut() {
            chip.icon = Some((icon.into(), color));
        }
        self
    }

    /// A chip was pressed: its key, or `None` for "All".
    pub fn on_toggle(
        mut self,
        f: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Chips {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scale = cx.scale();
        let palette = cx.palette();
        let none_on = self.chips.iter().all(|chip| !chip.on);
        // Material's filter chip in both skins: 32 dp high, 8 dp corners, the
        // container colour when it is on and an outline when it is not.
        let (on_bg, on_fg, off_fg, border) = (
            palette.secondary_container,
            palette.on_secondary_container,
            palette.on_surface_variant,
            palette.outline,
        );
        let hover = palette.hover;
        let chip = |id: ElementId,
                    label: SharedString,
                    on: bool,
                    dot: Option<Hsla>,
                    icon: Option<(Icon, Hsla)>,
                    key: Option<SharedString>| {
            let on_toggle = self.on_toggle.clone();
            h_flex()
                .id(id)
                .flex_none()
                .gap_1p5()
                .h(rems(2.))
                .px(rems(0.75))
                .rounded(scale.radius_chip)
                .border_1()
                .cursor_pointer()
                .text_size(scale.label)
                .font_weight(FontWeight::MEDIUM)
                .when(on, |chip| {
                    chip.bg(on_bg).border_color(on_bg).text_color(on_fg)
                })
                .when(!on, |chip| {
                    chip.border_color(border)
                        .text_color(off_fg)
                        .hover(move |style| style.bg(hover))
                })
                .when(on, |chip| chip.child(Icon::new(IconName::Check).xsmall()))
                .when_some(icon.filter(|_| !on), |chip, (icon, color)| {
                    chip.child(icon.xsmall().text_color(color))
                })
                .children(dot.map(|color| {
                    let strength = if on || none_on { 1. } else { 0.35 };
                    div()
                        .flex_none()
                        .size(rems(0.625))
                        .rounded_full()
                        .bg(color.opacity(strength))
                }))
                .child(label)
                .on_click(move |_, window, cx| {
                    if let Some(on_toggle) = &on_toggle {
                        on_toggle(key.as_ref(), window, cx);
                    }
                })
                .test_support()
        };
        let all = self.all.clone().map(|label| {
            chip(
                (self.id.clone(), SharedString::from("all")).into(),
                label,
                none_on,
                None,
                None,
                None,
            )
        });
        let chips: Vec<_> = self
            .chips
            .iter()
            .map(|c| {
                chip(
                    (self.id.clone(), c.key.clone()).into(),
                    c.label.clone(),
                    c.on,
                    c.dot,
                    c.icon.clone(),
                    Some(c.key.clone()),
                )
            })
            .collect();
        h_flex()
            .flex_wrap()
            .gap(scale.space_s)
            .children(all)
            .children(chips)
    }
}
