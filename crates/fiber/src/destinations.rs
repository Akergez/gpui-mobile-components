//! The application's sections and the way between them.
//!
//! | Width    | Pointer                          | Touch                                   |
//! |----------|----------------------------------|-----------------------------------------|
//! | Compact  | a bar along the bottom           | Material's navigation bar               |
//! | Medium   | an icon rail with tooltips       | a navigation rail, the primary on top   |
//! | Expanded | a sidebar with labels and counts | a navigation rail with labels           |
//!
//! The navigation bar belongs to the page: it is the *foot* of a section's
//! first page, taken from [`Destinations::bar`] and given to the
//! [`crate::Navigator`], which draws it under that page and no other. So it
//! moves with the page and a gesture of back reveals it with the page it
//! goes to, rather than appearing once the gesture has ended; deeper pages
//! have the whole height, and back.
//!
//! The content is drawn beside the rail or the sidebar; on a compact window
//! the pages keep clear of the system's navigation bar and the keyboard
//! themselves (the bar goes under the keyboard, the page stays above it; see
//! [Insets](crate::insets)). Use it inside an [`crate::AppFrame`] that is
//! `edge_to_edge`.
//!
//! Choosing a destination calls `on_select` with its key; the owner usually
//! puts the section's root page in its [`crate::NavigatorState`].

use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Icon, Sizable, Size, h_flex, v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ElementId, FontWeight, Pixels, RenderOnce, SharedString, StyleRefinement,
    Window, div, rems,
};

use crate::command::Command;
use crate::env::{Env, WidthClass};
use crate::identity::Count;
use crate::insets::Insets;
use crate::palette::ActivePalette;
use crate::scale::ActiveScale;

/// One section.
#[derive(Clone)]
pub struct Destination {
    key: SharedString,
    label: SharedString,
    icon: Icon,
    count: usize,
    urgent: bool,
    pinned: bool,
}

impl Destination {
    /// `key` is the section's stable name ("inbox"), `label` what is shown.
    pub fn new(
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: impl Into<Icon>,
    ) -> Self {
        Destination {
            key: key.into(),
            label: label.into(),
            icon: icon.into(),
            count: 0,
            urgent: false,
            pinned: false,
        }
    }

    /// How many things wait in it; `urgent` when they wait on the person.
    pub fn count(mut self, count: usize, urgent: bool) -> Self {
        self.count = count;
        self.urgent = urgent;
        self
    }

    /// At the far end of a rail or sidebar, apart from the others: Settings.
    pub fn pinned(mut self) -> Self {
        self.pinned = true;
        self
    }

    pub fn key(&self) -> &SharedString {
        &self.key
    }
}

type OnSelect = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type OnResize = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// The split handle beside the navigation is being dragged.
#[derive(Clone, PartialEq, Eq)]
struct NavDrag(ElementId);
/// Drag feedback is intentionally empty: the navigation width is the
/// feedback, not a second floating representation.
struct NavGhost;

impl Render for NavGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui_kit::Empty
    }
}

/// Width of the invisible grab strip straddling the navigation edge, in rems.
const NAV_GRIP_REMS: f32 = 0.5;
/// Dragging past this width (in rems) opens the sidebar; below it folds back
/// to the rail so labels never render crushed into a sliver.
const SIDEBAR_SNAP_THRESHOLD: f32 = 7.5;
/// Narrowest readable width (in rems) for the expanded sidebar.
const SIDEBAR_MIN_REMS: f32 = 11.;

/// Retained navigation width owned by [`Destinations`] itself so every
/// desktop rail is always draggable with no opt-in and no way to disable it.
#[derive(Default)]
struct NavWidthState {
    width: Option<f32>,
    last_nav_width: Option<f32>,
    last_expanded: Option<bool>,
}

/// The primary command's icon: the same 22 dp in the rail's FAB and the
/// sidebar's extended FAB, so folding the navigation cannot change it.
fn primary_icon(cx: &App) -> gpui_kit::Pixels {
    rems(1.375).to_pixels(cx.theme().font_size)
}

/// A section's icon: the same 20 dp in the rail's pill and the drawer's row.
fn nav_icon(cx: &App) -> gpui_kit::Pixels {
    rems(1.25).to_pixels(cx.theme().font_size)
}

/// The sections, around the page of the one selected.
#[derive(IntoElement)]
pub struct Destinations {
    id: ElementId,
    destinations: Vec<Destination>,
    selected: SharedString,
    on_select: Option<OnSelect>,
    header: Option<AnyElement>,
    header_expanded: Option<AnyElement>,
    primary: Option<Command>,
    content: Option<AnyElement>,
    prefer_rail: bool,
    expanded: Option<bool>,
    nav_width: Option<f32>,
    content_gutter: bool,
    on_resize: Option<OnResize>,
}

impl Destinations {
    pub fn new(id: impl Into<ElementId>, selected: impl Into<SharedString>) -> Self {
        Destinations {
            id: id.into(),
            destinations: Vec::new(),
            selected: selected.into(),
            on_select: None,
            header: None,
            header_expanded: None,
            primary: None,
            content: None,
            prefer_rail: false,
            expanded: None,
            nav_width: None,
            content_gutter: true,
            on_resize: None,
        }
    }

    pub fn destination(mut self, destination: Destination) -> Self {
        self.destinations.push(destination);
        self
    }

    /// The room between the navigation and the page. Material keeps the
    /// table's edge off the rail; `false` lets them meet at the handle, for
    /// applications whose pages bring their own margins.
    pub fn content_gutter(mut self, gutter: bool) -> Self {
        self.content_gutter = gutter;
        self
    }

    pub fn on_select(
        mut self,
        on_select: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(on_select));
        self
    }

    /// What heads the sidebar or the rail: the account, team or server
    /// switcher. In a rail it should be no wider than a rail's item (an
    /// [`crate::Avatar`]). A compact window shows none: the root page's app
    /// bar carries the switcher there.
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// What heads the stretched sidebar when it differs from the collapsed
    /// rail's [`Self::header`] (for example, an avatar with the server's name
    /// and address beside it).
    pub fn header_expanded(mut self, header: impl IntoElement) -> Self {
        self.header_expanded = Some(header.into_any_element());
        self
    }

    /// The application's primary command, at the top of a rail or sidebar.
    /// On a compact window the page's [`crate::Screen`] draws it as its FAB.
    pub fn primary(mut self, command: Command) -> Self {
        self.primary = Some(command);
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// A rail even where a sidebar fits: for an application whose sections'
    /// pages bring their own list column (aiddiction's inbox, projects and
    /// settings), so that a sidebar would be a second list beside it.
    pub fn prefer_rail(mut self, prefer_rail: bool) -> Self {
        self.prefer_rail = prefer_rail;
        self
    }

    /// Whether the navigation is stretched out (`true`: the sidebar, with
    /// labels) or drawn as the rail (`false`), whatever the window's width
    /// class would choose. What the person toggles. The items keep their
    /// heights and the room between them in both drawings, so that a rail
    /// stretching out does not move them up or down: the icon of a section
    /// stays at the height it was.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// The navigation's width in rems, once the person has dragged its edge:
    /// the rail's own, the sidebar's, or anything between. `None` follows the
    /// width class.
    pub fn nav_width(mut self, width: Option<f32>) -> Self {
        self.nav_width = width;
        self
    }

    /// Optional listener notified with the navigation's new width in rems
    /// whenever the person drags the split handle or toggles it. Dragging is
    /// always enabled by the design system regardless of whether this is set.
    pub fn on_resize(mut self, on_resize: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_resize = Some(Rc::new(on_resize));
        self
    }

    /// The navigation bar a compact window's section draws at the foot of
    /// its first page, for [`crate::Navigator::bar`]. `None` where the window
    /// has a rail or a sidebar: the bar is only a compact window's.
    ///
    /// The bar is the page's own, not the window's: the navigator draws it
    /// under the page it belongs to, so a gesture of back reveals it with the
    /// page it goes to and it never lies over the page in front.
    pub fn bar(&self, window: &Window, cx: &App) -> Option<Bar> {
        (Env::of(window, cx).width() == WidthClass::Compact).then(|| Bar {
            id: self.id.clone(),
            destinations: self.destinations.clone(),
            selected: self.selected.clone(),
            on_select: self.on_select.clone(),
        })
    }

    fn select(
        &self,
        key: SharedString,
    ) -> impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut App) + 'static {
        let on_select = self.on_select.clone();
        move |_, window, cx| {
            if let Some(on_select) = &on_select {
                on_select(&key, window, cx);
            }
        }
    }

    fn render_rail(
        &mut self,
        env: Env,
        labels: bool,
        insets: Insets,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let header = self.header.take();
        let palette = cx.palette();
        let scale = cx.scale();
        let touch = env.is_touch();
        let item = |destination: &Destination| {
            let selected = destination.key == self.selected;
            let (bg, fg) = if selected {
                (palette.secondary_container, palette.on_secondary_container)
            } else {
                (gpui_kit::transparent_black(), palette.on_surface_variant)
            };
            // Material's rail indicator: a 56 by 32 dp pill with a 20 dp icon.
            let icon_box = div()
                .relative()
                .w(rems(3.5))
                .h(rems(2.))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(bg)
                .text_color(fg)
                // The design kit's rail item: the same 20 dp icon as the drawer's row.
                .child(destination.icon.clone().with_size(Size::Size(nav_icon(cx))))
                .child(
                    div()
                        .absolute()
                        .top(rems(-0.25))
                        .right(rems(-0.25))
                        .child(Count::new(destination.count).urgent(destination.urgent)),
                );
            let hover = palette.hover;
            v_flex()
                .id(ElementId::Name(destination.key.clone()))
                .items_center()
                .justify_center()
                .gap_1()
                .cursor_pointer()
                // The same height as a sidebar's row, so that stretching the
                // rail out does not move the icons: they keep their heights.
                .when(!labels && !touch, |item| item.h(scale.control_large))
                .when(!touch && !selected, |item| {
                    item.hover(move |style| style.bg(hover)).rounded_full()
                })
                .child(icon_box)
                .when(labels || touch, |item| {
                    item.child(
                        div()
                            .text_size(rems(0.75))
                            .when(selected, |label| {
                                label
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(palette.on_surface)
                            })
                            .when(!selected, |label| {
                                label.text_color(palette.on_surface_variant)
                            })
                            .child(destination.label.clone()),
                    )
                })
                .when(!touch, |item| {
                    let label = destination.label.clone();
                    item.tooltip(move |window, cx| crate::kit::tooltip(label.clone(), window, cx))
                })
                .on_click(self.select(destination.key.clone()))
                .test_support()
        };
        let primary = self.primary.as_ref().map(|command| {
            // Material 3 FAB: 56 dp, a 16 dp corner, the primary container.
            // The rail's one primary action is not a round icon button.
            let (icon, label, run) = (
                command.icon_ref().cloned(),
                command.button_label(),
                command.clone(),
            );
            let disabled = command.is_disabled();
            div()
                .id(command.id().clone())
                .size(scale.fab)
                .rounded(scale.radius_fab)
                .bg(palette.primary_container)
                .text_color(palette.on_primary_container)
                .shadow_lg()
                .occlude()
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .when(disabled, |fab| fab.opacity(0.38))
                .children(icon.map(|icon| icon.with_size(Size::Size(primary_icon(cx)))))
                .tooltip(move |window, cx| crate::kit::tooltip(label.clone(), window, cx))
                .on_click(move |_, window, cx| {
                    if !disabled {
                        run.run(window, cx);
                    }
                })
                .test_support()
        });
        v_flex()
            .flex_none()
            .w(scale.rail)
            .h_full()
            .items_center()
            .gap(gpui_kit::rems(0.125))
            .pt(scale.space_s.to_pixels(window.rem_size()) + insets.top)
            .pb(scale.space_s.to_pixels(window.rem_size()) + insets.bars)
            // Material's rail is the low container with no edge: what tells it
            // from the page is its own surface.
            .bg(palette.surface_low)
            .children(header.map(|header| div().pb(scale.space_s).child(header)))
            .children(primary.map(|primary| div().pb(scale.space_s).child(primary)))
            .children(self.destinations.iter().filter(|d| !d.pinned).map(item))
            .child(div().flex_1())
            .children(self.destinations.iter().filter(|d| d.pinned).map(item))
            .into_any_element()
    }

    fn render_sidebar(&mut self, env: Env, width: Pixels, cx: &App) -> AnyElement {
        let header = self.header_expanded.take().or_else(|| self.header.take());
        let palette = cx.palette();
        let scale = cx.scale();
        let touch = env.is_touch();
        // Material's navigation drawer item: a pill of the control's height,
        // 16 dp of room at each side, the container colour when it is open.
        let row = |destination: &Destination| {
            let selected = destination.key == self.selected;
            let (hover, accent, accent_fg) = (
                palette.hover,
                palette.secondary_container,
                palette.on_secondary_container,
            );
            h_flex()
                .id(ElementId::Name(destination.key.clone()))
                .h(if touch {
                    scale.target
                } else {
                    scale.control_large
                })
                .px(scale.space_l)
                .gap(scale.space_m)
                .rounded_full()
                .cursor_pointer()
                .when(selected, |row| {
                    row.bg(accent)
                        .text_color(accent_fg)
                        .font_weight(FontWeight::MEDIUM)
                })
                .when(!selected, |row| row.hover(move |style| style.bg(hover)))
                // The same 20 dp icon as the rail's pill: folding the
                // navigation must not change the sections' icons.
                .child(destination.icon.clone().with_size(Size::Size(nav_icon(cx))))
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .text_size(scale.label)
                        .child(destination.label.clone()),
                )
                .child(Count::new(destination.count).urgent(destination.urgent))
                .on_click(self.select(destination.key.clone()))
                .test_support()
        };
        let primary = self.primary.as_ref().map(|command| {
            // The extended FAB of the design kit: the FAB's height and
            // corner, the primary container, a 22 dp icon and its label. The
            // rail draws the same primary as the FAB, so folding the
            // navigation changes the shape, not the icon's size.
            let (icon, label, run) = (
                command.icon_ref().cloned(),
                command.button_label(),
                command.clone(),
            );
            let disabled = command.is_disabled();
            let mut fab = crate::kit::button(command.id().clone(), cx)
                .label(label)
                .h(scale.fab)
                .rounded(scale.radius_fab.to_pixels(cx.theme().font_size))
                .bg(palette.primary_container)
                .text_color(palette.on_primary_container)
                .px(rems(1.25))
                .shadow_lg()
                .disabled(disabled)
                .when(disabled, |fab| fab.opacity(0.38))
                .on_click(move |_, window, cx| run.run(window, cx))
                .w_full();
            if let Some(icon) = icon {
                fab = fab.icon(icon.with_size(Size::Size(primary_icon(cx))));
            }
            fab
        });
        v_flex()
            .flex_none()
            .w(width)
            .h_full()
            .p_2()
            .gap_0p5()
            .bg(palette.surface_low)
            .text_color(palette.on_surface)
            .children(header.map(|header| div().pb_2().child(header)))
            .children(primary.map(|primary| div().pb_2().child(primary)))
            .children(self.destinations.iter().filter(|d| !d.pinned).map(row))
            .child(div().flex_1())
            .children(self.destinations.iter().filter(|d| d.pinned).map(row))
            .into_any_element()
    }
}

impl RenderOnce for Destinations {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = Env::of(window, cx);
        let insets = Insets::of(window);
        let scale = cx.scale();
        let content = self
            .content
            .take()
            .unwrap_or_else(|| div().into_any_element());
        // Stretched out or not: what the person chose, else what the width
        // has room for. A finger always gets the rail with labels.
        let expanded = match self.expanded {
            // A window with room for the sidebar takes the person's choice;
            // a narrow one keeps the rail, which is all it has room for.
            // A window with room for the sidebar takes the person's choice; a
            // compact one keeps the rail. Medium has room for the sidebar too,
            // which is what the split handle stretches the rail into.
            Some(expanded) if env.width() != WidthClass::Compact && !env.is_touch() => expanded,
            _ => env.width() == WidthClass::Expanded && !self.prefer_rail && !env.is_touch(),
        };
        match env.width() {
            // The bar is the first page's foot ([`Destinations::bar`], the
            // navigator's), and the pages keep the bottom room themselves:
            // they move, the bar moves with the page it belongs to.
            WidthClass::Compact => div()
                .id(self.id.clone())
                .size_full()
                .child(content)
                .into_any_element(),
            WidthClass::Medium | WidthClass::Expanded => {
                let id = self.id.clone();
                let on_resize = self.on_resize.clone();
                let palette = cx.palette();
                let rem = window.rem_size();
                let min_rems = scale.rail.0;
                let default_sidebar_rems = scale.sidebar.0;
                let rail_width = scale.rail.to_pixels(rem);
                let max_rems = (f32::from(window.viewport_size().width) / f32::from(rem) - 24.)
                    .max(min_rems);

                // Destinations owns its dragged width so every desktop rail is
                // always draggable with no option to disable it. External
                // `nav_width`/`expanded` changes still take effect when they
                // change from the previous frame (e.g. keyboard toggle or
                // restored config), while user drags always win afterwards.
                let nav_state = window.use_keyed_state(
                    (id.clone(), "fiber-nav-width"),
                    cx,
                    |_, _| NavWidthState::default(),
                );
                let stored_width = nav_state.update(cx, |state, _| {
                    if self.nav_width != state.last_nav_width {
                        state.last_nav_width = self.nav_width;
                        if let Some(w) = self.nav_width {
                            state.width = Some(w);
                        }
                    }
                    if self.expanded != state.last_expanded {
                        state.last_expanded = self.expanded;
                        if let Some(exp) = self.expanded
                            && self.nav_width.is_none()
                        {
                            state.width = Some(if exp {
                                default_sidebar_rems
                            } else {
                                min_rems
                            });
                        }
                    }
                    state.width
                });

                let default_rems = if expanded {
                    default_sidebar_rems
                } else {
                    min_rems
                };
                let effective_rems = stored_width
                    .or(self.nav_width)
                    .unwrap_or(default_rems)
                    .clamp(min_rems, max_rems);
                let width = rems(effective_rems).to_pixels(rem);
                let is_sidebar = !env.is_touch() && width > rail_width;

                let side_view = if is_sidebar {
                    self.render_sidebar(env, width, cx)
                } else {
                    self.render_rail(env, env.is_touch(), insets, window, cx)
                };
                let side_width = if is_sidebar { width } else { rail_width };

                let mut outer = h_flex()
                    .id(id.clone())
                    .relative()
                    .size_full()
                    .child(
                        div()
                            .flex_none()
                            .w(side_width)
                            .h_full()
                            .overflow_hidden()
                            .child(side_view),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .pb(insets.typing())
                            .when(self.content_gutter, |page| page.pl(scale.space_l))
                            .child(content),
                    );

                // Pointer windows always get the draggable split handle,
                // painted last over the edge so page content can never steal
                // pointer events from it.
                if !env.is_touch() {
                    let drag_id = id.clone();
                    let nav_state_drag = nav_state.clone();
                    let on_resize_drag = on_resize.clone();
                    outer = outer.on_drag_move(
                        move |moved: &gpui_kit::DragMoveEvent<NavDrag>, window, cx| {
                            if moved.drag(cx).0 != drag_id {
                                return;
                            }
                            let rem = window.rem_size();
                            let x = moved.event.position.x - moved.bounds.left();
                            let max = (f32::from(window.viewport_size().width) / f32::from(rem)
                                - 24.)
                                .max(min_rems);
                            let raw = (f32::from(x) / f32::from(rem)).clamp(min_rems, max);
                            let next = if raw < SIDEBAR_SNAP_THRESHOLD {
                                min_rems
                            } else {
                                raw.max(SIDEBAR_MIN_REMS.min(max))
                            };
                            nav_state_drag.update(cx, |state, _| {
                                state.width = Some(next);
                            });
                            if let Some(on_resize) = &on_resize_drag {
                                on_resize(next, window, cx);
                            }
                            window.refresh();
                        },
                    );

                    let focus = palette.primary;
                    let drag_token = NavDrag(id.clone());
                    let grip = rems(NAV_GRIP_REMS);
                    let half_grip = rems(NAV_GRIP_REMS * 0.5).to_pixels(rem);
                    let handle = div()
                        .id((id, "nav-handle"))
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(side_width - half_grip)
                        .w(grip)
                        .flex()
                        .justify_center()
                        .cursor_col_resize()
                        .occlude()
                        .group("fiber-nav-handle")
                        .child(
                            div()
                                .w(rems(0.125))
                                .h_full()
                                .group_hover("fiber-nav-handle", move |mark| mark.bg(focus)),
                        )
                        .on_drag(drag_token, |_, _, _, cx| cx.new(|_| NavGhost))
                        .on_click(move |click, window, cx| {
                            if click.click_count() == 2 {
                                let next = if is_sidebar {
                                    min_rems
                                } else {
                                    default_sidebar_rems.min(max_rems)
                                };
                                nav_state.update(cx, |state, _| {
                                    state.width = Some(next);
                                });
                                if let Some(on_resize) = &on_resize {
                                    on_resize(next, window, cx);
                                }
                                window.refresh();
                            }
                        })
                        .test_support();
                    outer = outer.child(handle);
                }

                outer.into_any_element()
            }
        }
    }
}

/// A compact window's navigation bar: the foot of a section's first page.
///
/// Taken from [`Destinations::bar`] and given to [`crate::Navigator::bar`],
/// which draws it under the page it belongs to — so the bar goes with the
/// page: a gesture of back reveals it together with the page it goes to,
/// and it is never laid over the page in front. A cached view: the same from
/// frame to frame while a page scrolls above it, drawn again only when what
/// it shows changes.
#[derive(Clone, IntoElement)]
pub struct Bar {
    id: ElementId,
    destinations: Vec<Destination>,
    selected: SharedString,
    on_select: Option<OnSelect>,
}

impl RenderOnce for Bar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let insets = Insets::of(window);
        let palette = cx.palette();
        let scale = cx.scale();
        // Material's navigation bar is the container colour with no edge above
        // it: what tells it from the page is its own surface.
        let background = palette.surface_container;
        let border = palette.surface_container;
        let height = scale.navigation_bar.to_pixels(window.rem_size()) + insets.bars;
        let look = BarLook {
            items: self
                .destinations
                .iter()
                .map(|d| (d.key.clone(), d.label.clone(), d.count, d.urgent))
                .collect(),
            selected: self.selected.clone(),
            height,
            bars: insets.bars,
            background,
            border,
            palette,
        };
        let handlers = BarHandlers {
            icons: self.destinations.iter().map(|d| d.icon.clone()).collect(),
            on_select: self.on_select.clone(),
        };
        let style = StyleRefinement::default().flex_none().w_full().h(height);
        crate::cache::part(
            (self.id, "bar"),
            look,
            handlers,
            draw_bar,
            style,
            window,
            cx,
        )
    }
}

/// What the navigation bar shows; see [`crate::cache`].
#[derive(PartialEq)]
struct BarLook {
    /// Each destination's key, label, count and urgency.
    items: Vec<(SharedString, SharedString, usize, bool)>,
    selected: SharedString,
    height: gpui_kit::Pixels,
    bars: gpui_kit::Pixels,
    background: gpui_kit::Hsla,
    border: gpui_kit::Hsla,
    palette: crate::palette::Palette,
}

struct BarHandlers {
    /// Told apart by their destination's key, not compared.
    icons: Vec<Icon>,
    on_select: Option<OnSelect>,
}

fn draw_bar(
    look: &BarLook,
    handlers: &BarHandlers,
    _: &mut Window,
    cx: &mut gpui_kit::Context<crate::cache::Part<BarLook, BarHandlers>>,
) -> AnyElement {
    let palette = look.palette;
    let bar = cx.entity().downgrade();
    h_flex()
        .size_full()
        .pb(look.bars)
        .bg(look.background)
        .children(look.items.iter().zip(&handlers.icons).map(
            |((key, label, count, urgent), icon)| {
                let selected = *key == look.selected;
                let (pill_bg, pill_fg) = if selected {
                    (palette.secondary_container, palette.on_secondary_container)
                } else {
                    (gpui_kit::transparent_black(), palette.on_surface_variant)
                };
                let (bar, chosen) = (bar.clone(), key.clone());
                v_flex()
                    .id(ElementId::Name(key.clone()))
                    .flex_1()
                    .h_full()
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .cursor_pointer()
                    .child(
                        div()
                            .relative()
                            .w(rems(4.))
                            .h(rems(2.))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(pill_bg)
                            .text_color(pill_fg)
                            .child(icon.clone())
                            .child(
                                div()
                                    .absolute()
                                    .top(rems(-0.25))
                                    .left(rems(2.25))
                                    .child(Count::new(*count).urgent(*urgent)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(rems(0.75))
                            .when(selected, |label| {
                                label
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(palette.on_surface)
                            })
                            .when(!selected, |label| {
                                label.text_color(palette.on_surface_variant)
                            })
                            .child(label.clone()),
                    )
                    // The handler of the frame of the press, not of the frame
                    // the bar was drawn in.
                    .on_click(move |_, window, cx| {
                        let on_select = bar.upgrade().and_then(|bar| {
                            bar.read(cx).handlers().and_then(|h| h.on_select.clone())
                        });
                        if let Some(on_select) = on_select {
                            on_select(&chosen, window, cx);
                        }
                    })
                    .test_support()
            },
        ))
        .into_any_element()
}
