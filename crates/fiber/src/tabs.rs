//! Two or more views of the same thing, one of them up: Expenses or Income,
//! Billable or All.
//!
//! Material's tabs, drawn so that the page reads as one surface: the bar is
//! the low container, the tab that is up is the page's own surface with its
//! top corners rounded, and the others are the bare labels on the bar, so
//! they melt into what is behind them. The tab that is up is a continuation
//! of the content under it, not a pill floating over it.
//!
//! Use it to switch *what is shown* ([`crate::Segments`] is the control
//! that picks a value in a form). Controlled: the owner keeps which tab is
//! up.

use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use gpui_kit::{App, ElementId, FontWeight, RenderOnce, SharedString, Window, div};

use crate::env::Env;
use crate::palette::ActivePalette;
use crate::scale::ActiveScale;

type OnChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    tabs: Vec<(SharedString, SharedString)>,
    selected: SharedString,
    on_change: Option<OnChange>,
    fill: bool,
}

impl Tabs {
    /// `selected` is the key of the tab that is up.
    pub fn new(id: impl Into<ElementId>, selected: impl Into<SharedString>) -> Self {
        Tabs {
            id: id.into(),
            tabs: Vec::new(),
            selected: selected.into(),
            on_change: None,
            fill: false,
        }
    }

    pub fn tab(mut self, key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.tabs.push((key.into(), label.into()));
        self
    }

    pub fn on_change(
        mut self,
        on_change: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(on_change));
        self
    }

    /// Whether the tabs divide the bar between them (a switch that spans its
    /// page) rather than hugging their labels (the default, for a strip over
    /// the content it switches).
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = Env::of(window, cx);
        let scale = cx.scale();
        let palette = cx.palette();
        let touch = env.is_touch();
        let fill = self.fill;
        let tabs = self.tabs.into_iter().map(|(key, label)| {
            let on = key == self.selected;
            let on_change = self.on_change.clone();
            let chosen = key.clone();
            div()
                .id(ElementId::Name(key))
                .flex_none()
                .h_full()
                .px(scale.space_xl)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_size(scale.label)
                .font_weight(FontWeight::MEDIUM)
                .rounded_t(scale.radius_fab)
                // The tab that is up is the page's surface: it continues into
                // the content under it, with a rounded top and no seam.
                .when(on, |tab| {
                    tab.bg(palette.surface).text_color(palette.primary)
                })
                .when(!on, |tab| {
                    tab.text_color(palette.on_surface_variant)
                        .when(!touch, |tab| {
                            tab.hover(move |style| style.bg(palette.hover))
                        })
                })
                .when(fill, |tab| tab.flex_1())
                .child(div().truncate().child(label))
                .on_click(move |_, window, cx| {
                    if !on && let Some(on_change) = &on_change {
                        on_change(&chosen, window, cx);
                    }
                })
                .test_support()
        });
        h_flex()
            .id(self.id)
            .w_full()
            .flex_none()
            .h(scale.tab)
            .items_end()
            // The bar is what the window is made of; only the tab that is up
            // is the page.
            .bg(palette.surface_low)
            .children(tabs)
            .into_any_element()
    }
}
