//! A flat, variable-length list of folders or views (such as Inbox, All, and
//! user-defined folders): a vertical scrollable rail on a desktop, and a
//! horizontal strip of Material 3 filter chips on a phone.
//!
//! Unlike [`crate::Destinations`], which holds 3 to 5 fixed top-level
//! sections and becomes a bottom navigation bar on a phone, [`Folders`] never
//! puts a variable number of user folders into a bottom bar. On a wide or
//! medium window it draws the same Material 3 rail (with an always-draggable
//! split edge that stretches it into a labelled sidebar); on a compact window
//! it draws no rail and offers [`Folders::strip`] so the list page can show
//! the folders as a horizontally scrollable row of filter chips.

use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{Icon, IconName, Sizable as _, Size, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, DragMoveEvent, ElementId, Empty, FontWeight, MouseButton, Pixels,
    Point, RenderOnce, SharedString, Window, div, rems,
};

use crate::env::{Env, WidthClass};
use crate::insets::Insets;
use crate::item_actions::ItemActions;
use crate::palette::ActivePalette;
use crate::scale::ActiveScale;
use crate::touch;

/// One folder or flat view in [`Folders`].
pub struct Folder {
    key: SharedString,
    label: SharedString,
    icon: Option<Icon>,
    count: usize,
    urgent: bool,
    unread: bool,
    actions: Option<ItemActions>,
}

impl Folder {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Folder {
            key: key.into(),
            label: label.into(),
            icon: None,
            count: 0,
            urgent: false,
            unread: false,
            actions: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// A numeric badge (for example, unread mentions). When `urgent` is set
    /// the badge uses the error container rather than the primary accent.
    pub fn count(mut self, count: usize, urgent: bool) -> Self {
        self.count = count;
        self.urgent = urgent;
        self
    }

    /// A quiet unread dot when `count` is zero.
    pub fn unread(mut self, unread: bool) -> Self {
        self.unread = unread;
        self
    }

    /// Context menu actions for this folder (rename, delete, etc.).
    pub fn actions(mut self, actions: ItemActions) -> Self {
        self.actions = Some(actions);
        self
    }
}

type OnSelect = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type OnResize = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// The drag payload carried while the folder rail's edge is dragged.
#[derive(Clone)]
struct FolderNavDrag {
    id: ElementId,
    start_x: Pixels,
    start_width: Pixels,
}

#[derive(Default)]
struct FolderNavState {
    width: Option<f32>,
    last_nav_width: Option<f32>,
}

/// A flat, variable-length folder switcher: vertical scrollable rail on
/// desktop, horizontal filter chips strip on compact windows.
#[derive(IntoElement)]
pub struct Folders {
    id: ElementId,
    folders: Vec<Folder>,
    selected: SharedString,
    on_select: Option<OnSelect>,
    header: Option<AnyElement>,
    header_expanded: Option<AnyElement>,
    content: Option<AnyElement>,
    nav_width: Option<f32>,
    on_resize: Option<OnResize>,
    strip_scroll: Option<gpui_kit::ScrollHandle>,
}

impl Folders {
    pub fn new(id: impl Into<ElementId>, selected: impl Into<SharedString>) -> Self {
        Folders {
            id: id.into(),
            folders: Vec::new(),
            selected: selected.into(),
            on_select: None,
            header: None,
            header_expanded: None,
            content: None,
            nav_width: None,
            on_resize: None,
            strip_scroll: None,
        }
    }

    pub fn folder(mut self, folder: Folder) -> Self {
        self.folders.push(folder);
        self
    }

    pub fn folders(mut self, folders: impl IntoIterator<Item = Folder>) -> Self {
        self.folders.extend(folders);
        self
    }

    pub fn on_select(
        mut self,
        on_select: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(on_select));
        self
    }

    /// What heads the collapsed rail (for example, an account/team switcher).
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// What heads the expanded sidebar when the rail is stretched wide.
    pub fn header_expanded(mut self, header: impl IntoElement) -> Self {
        self.header_expanded = Some(header.into_any_element());
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    pub fn nav_width(mut self, width: Option<f32>) -> Self {
        self.nav_width = width;
        self
    }

    pub fn on_resize(mut self, on_resize: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_resize = Some(Rc::new(on_resize));
        self
    }

    /// Retains scroll position and single-axis touch locking on the compact
    /// horizontal filter chips strip.
    pub fn strip_scroll(mut self, scroll: &crate::prim::HorizontalScroll) -> Self {
        self.strip_scroll = Some(scroll.handle());
        self
    }

    /// The horizontally scrollable Material 3 filter chips strip for a compact
    /// window. Returns `None` on medium and expanded windows where the rail is
    /// shown instead.
    pub fn strip(&self, window: &Window, cx: &App) -> Option<AnyElement> {
        if Env::of(window, cx).width() != WidthClass::Compact {
            return None;
        }
        Some(self.render_chips_strip(cx))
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

    fn render_chips_strip(&self, cx: &App) -> AnyElement {
        let palette = cx.palette();
        let scale = cx.scale();
        let chips = self.folders.iter().map(|folder| {
            let selected = folder.key == self.selected;
            let on_select = self.select(folder.key.clone());
            let chip = h_flex()
                .id(ElementId::Name(format!("folder-chip-{}", folder.key).into()))
                .flex_none()
                .h(scale.control_small)
                .px(scale.space_m)
                .gap(scale.space_xs)
                .items_center()
                .rounded_full()
                .cursor_pointer()
                .text_size(scale.label)
                .font_weight(if selected {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                })
                .when(selected, |chip| {
                    chip.bg(palette.secondary_container)
                        .text_color(palette.on_secondary_container)
                })
                .when(!selected, |chip| {
                    chip.bg(palette.surface_container)
                        .text_color(palette.on_surface_variant)
                })
                .child(folder.label.clone())
                .when(folder.count > 0, |chip| {
                    chip.child(count_badge(folder.count, folder.urgent, cx))
                })
                .when(folder.count == 0 && folder.unread, |chip| {
                    chip.child(unread_dot(cx))
                })
                .on_click(on_select);
            match &folder.actions {
                Some(actions) => actions.clone().wrap(chip, cx),
                None => chip.test_support().into_any_element(),
            }
        });
        use crate::prim::Scrolls as _;
        h_flex()
            .id((self.id.clone(), "strip"))
            .flex_none()
            .w_full()
            .scrolls_x()
            .when_some(self.strip_scroll.as_ref(), |bar, handle| {
                bar.track_scroll(handle)
            })
            .px(scale.space_m)
            .py(scale.space_xs)
            .gap(scale.space_s)
            .bg(palette.surface_low)
            .children(chips)
            .into_any_element()
    }

    fn render_rail(
        &mut self,
        env: Env,
        insets: Insets,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let header = self.header.take();
        let palette = cx.palette();
        let scale = cx.scale();
        let touch = env.is_touch();
        let icon_px = rems(1.25).to_pixels(window.rem_size());
        let items: Vec<AnyElement> = self
            .folders
            .iter()
            .map(|folder| {
                let selected = folder.key == self.selected;
                let (bg, fg) = if selected {
                    (palette.secondary_container, palette.on_secondary_container)
                } else {
                    (gpui_kit::transparent_black(), palette.on_surface_variant)
                };
                let icon = folder
                    .icon
                    .clone()
                    .unwrap_or_else(|| Icon::new(IconName::Folder));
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
                    .child(icon.with_size(Size::Size(icon_px)))
                    .when(folder.count > 0, |box_div| {
                        box_div.child(
                            div()
                                .absolute()
                                .top(rems(0.0625))
                                .right(rems(0.375))
                                .child(count_badge(folder.count, folder.urgent, cx)),
                        )
                    })
                    .when(folder.count == 0 && folder.unread, |box_div| {
                        box_div.child(
                            div()
                                .absolute()
                                .top(rems(0.25))
                                .right(rems(0.625))
                                .child(unread_dot(cx)),
                        )
                    });
                let item = v_flex()
                    .id(ElementId::Name(format!("folder-{}", folder.key).into()))
                    .flex_none()
                    .w_full()
                    .py(scale.space_xs)
                    .px(scale.space_xs)
                    .gap(rems(0.1875))
                    .items_center()
                    .cursor_pointer()
                    .child(icon_box)
                    .child(
                        div()
                            .w_full()
                            .text_center()
                            .truncate()
                            .text_size(scale.small)
                            .font_weight(if selected {
                                FontWeight::MEDIUM
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(if selected {
                                palette.on_surface
                            } else {
                                palette.on_surface_variant
                            })
                            .child(folder.label.clone()),
                    )
                    .when(!touch, |item| {
                        let label = folder.label.clone();
                        item.tooltip(move |window, cx| crate::kit::tooltip(label.clone(), window, cx))
                    })
                    .on_click(self.select(folder.key.clone()));
                match &folder.actions {
                    Some(actions) => actions.clone().wrap(item, cx),
                    None => item.test_support().into_any_element(),
                }
            })
            .collect();

        let list = touch::scroll_y(
            (self.id.clone(), "rail-scroll"),
            env,
            v_flex()
                .w_full()
                .items_center()
                .gap(rems(0.125))
                .children(items),
        );

        v_flex()
            .flex_none()
            .w(scale.rail)
            .h_full()
            .items_center()
            .pt(scale.space_s.to_pixels(window.rem_size()) + insets.top)
            .pb(scale.space_s.to_pixels(window.rem_size()) + insets.bars)
            .bg(palette.surface_low)
            .children(header.map(|header| div().flex_none().pb(scale.space_s).child(header)))
            .child(div().flex_1().min_h_0().w_full().child(list))
            .into_any_element()
    }

    fn render_sidebar(&mut self, env: Env, width: Pixels, window: &Window, cx: &App) -> AnyElement {
        let header = self.header_expanded.take().or_else(|| self.header.take());
        let palette = cx.palette();
        let scale = cx.scale();
        let touch = env.is_touch();
        let icon_px = rems(1.25).to_pixels(window.rem_size());
        let items: Vec<AnyElement> = self
            .folders
            .iter()
            .map(|folder| {
                let selected = folder.key == self.selected;
                let (hover, accent, accent_fg) = (
                    palette.hover,
                    palette.secondary_container,
                    palette.on_secondary_container,
                );
                let icon = folder
                    .icon
                    .clone()
                    .unwrap_or_else(|| Icon::new(IconName::Folder));
                let row = h_flex()
                    .id(ElementId::Name(format!("folder-{}", folder.key).into()))
                    .flex_none()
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
                    .when(!selected, |row| {
                        row.text_color(palette.on_surface_variant)
                            .hover(move |style| style.bg(hover))
                    })
                    .child(icon.with_size(Size::Size(icon_px)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(scale.label)
                            .child(folder.label.clone()),
                    )
                    .when(folder.count > 0, |row| {
                        row.child(count_badge(folder.count, folder.urgent, cx))
                    })
                    .when(folder.count == 0 && folder.unread, |row| {
                        row.child(unread_dot(cx))
                    })
                    .on_click(self.select(folder.key.clone()));
                match &folder.actions {
                    Some(actions) => actions.clone().wrap(row, cx),
                    None => row.test_support().into_any_element(),
                }
            })
            .collect();

        let list = touch::scroll_y(
            (self.id.clone(), "sidebar-scroll"),
            env,
            v_flex().w_full().gap(rems(0.125)).children(items),
        );

        v_flex()
            .flex_none()
            .w(width)
            .h_full()
            .px(scale.space_m)
            .py(scale.space_s)
            .bg(palette.surface_low)
            .children(header.map(|header| div().flex_none().pb(scale.space_s).child(header)))
            .child(div().flex_1().min_h_0().w_full().child(list))
            .into_any_element()
    }
}

impl RenderOnce for Folders {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = Env::of(window, cx);
        let insets = Insets::of(window);
        let content = self
            .content
            .take()
            .unwrap_or_else(|| div().into_any_element());

        if env.width() == WidthClass::Compact {
            return div()
                .id(self.id)
                .size_full()
                .child(content)
                .into_any_element();
        }

        let scale = cx.scale();
        let rem = window.rem_size();
        let min_rems = scale.rail.0;
        let max_rems = 16.0_f32;
        let default_sidebar_rems = 13.0_f32;
        let rail_width = scale.rail.to_pixels(rem);
        let id = self.id.clone();
        let on_resize = self.on_resize.clone();

        let nav_state = window.use_keyed_state(
            (id.clone(), "fiber-folders-width"),
            cx,
            |_, _| FolderNavState::default(),
        );
        let stored_width = nav_state.update(cx, |state, _| {
            if self.nav_width != state.last_nav_width {
                state.last_nav_width = self.nav_width;
                if let Some(w) = self.nav_width {
                    state.width = Some(w);
                }
            }
            state.width
        });

        let effective_rems = stored_width
            .or(self.nav_width)
            .unwrap_or(min_rems)
            .clamp(min_rems, max_rems);
        let width = rems(effective_rems).to_pixels(rem);
        let is_sidebar = !env.is_touch() && width > rail_width;

        let side_view = if is_sidebar {
            self.render_sidebar(env, width, window, cx)
        } else {
            self.render_rail(env, insets, window, cx)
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
                    .child(content),
            );

        if !env.is_touch() {
            let drag_id = id.clone();
            let nav_state_drag = nav_state.clone();
            let on_resize_drag = on_resize.clone();
            outer = outer.on_drag_move(move |moved: &DragMoveEvent<FolderNavDrag>, window, cx| {
                let drag = moved.drag(cx);
                if drag.id != drag_id {
                    return;
                }
                let rem_px = f32::from(window.rem_size()).max(1.0);
                let delta = moved.event.position.x - drag.start_x;
                let target_rems =
                    (f32::from(drag.start_width + delta) / rem_px).clamp(min_rems, max_rems);
                let snapped = if target_rems < min_rems + 1.5 {
                    min_rems
                } else {
                    target_rems
                };
                nav_state_drag.update(cx, |state, cx| {
                    state.width = Some(snapped);
                    cx.notify();
                });
                if let Some(on_resize) = &on_resize_drag {
                    on_resize(snapped, window, cx);
                }
            });

            let handle_drag_id = id.clone();
            let handle_nav_state = nav_state.clone();
            let handle_on_resize = on_resize.clone();
            let accent = cx.palette().primary;
            let grip = rems(0.5);
            let half_grip = rems(0.25).to_pixels(rem);
            outer = outer.child(
                div()
                    .id((id.clone(), "folders-handle"))
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(side_width - half_grip)
                    .w(grip)
                    .occlude()
                    .cursor_col_resize()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .w(rems(0.125))
                            .h_full()
                            .hover(move |style| style.bg(accent.opacity(0.6))),
                    )
                    .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                        cx.stop_propagation();
                        if event.click_count == 2 {
                            let target = if is_sidebar {
                                min_rems
                            } else {
                                default_sidebar_rems
                            };
                            handle_nav_state.update(cx, |state, cx| {
                                state.width = Some(target);
                                cx.notify();
                            });
                            if let Some(on_resize) = &handle_on_resize {
                                on_resize(target, window, cx);
                            }
                        }
                    })
                    .on_drag(
                        FolderNavDrag {
                            id: handle_drag_id,
                            start_x: Point::<Pixels>::default().x,
                            start_width: side_width,
                        },
                        move |drag, position, _, cx| {
                            let mut drag = drag.clone();
                            drag.start_x = position.x;
                            cx.new(|_| FolderDragGhost(drag))
                        },
                    )
                    .test_support(),
            );
        }

        outer.into_any_element()
    }
}

struct FolderDragGhost(FolderNavDrag);

impl gpui_kit::Render for FolderDragGhost {
    fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        let _ = &self.0;
        Empty
    }
}

fn count_badge(count: usize, urgent: bool, cx: &App) -> AnyElement {
    let palette = cx.palette();
    let (bg, fg) = if urgent {
        (palette.error, palette.on_error)
    } else {
        (palette.primary, palette.on_primary)
    };
    let text = if count > 99 {
        "99+".to_string()
    } else {
        count.to_string()
    };
    div()
        .flex_none()
        .h(rems(1.125))
        .min_w(rems(1.125))
        .px(rems(0.3125))
        .rounded_full()
        .bg(bg)
        .text_color(fg)
        .text_size(rems(0.6875))
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .items_center()
        .justify_center()
        .child(text)
        .into_any_element()
}

fn unread_dot(cx: &App) -> AnyElement {
    div()
        .flex_none()
        .size(rems(0.4375))
        .rounded_full()
        .bg(cx.palette().primary)
        .into_any_element()
}

// Keep Bounds imported only if needed in future; silence unused warning cleanly.
const _: Option<Bounds<Pixels>> = None;
