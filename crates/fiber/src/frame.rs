//! The window's frame: its title bar (or the room the status bar takes on a
//! phone), the content, the status bar a desktop has, and the layers drawn
//! over everything — the touch sheets and the snackbar.
//!
//! Put one [`AppFrame`] at the top of each window, under gpui-kit's `Root`.
//! On a desktop the title bar is Material's window chrome: the low container,
//! no hairline under it, 44 px tall, holding the application's tile and name
//! and whatever it puts after them — a search box with its shortcut, the
//! window's commands. A desktop also has a status bar along the bottom, 28 px
//! of the low container for what is true of the window right now.
//!
//! On a phone there is no window to drag: the touch skin draws no bar at all
//! (the pages' own app bars sit right under the status bar), and a phone with
//! a pointer gets a plain strip under the status bar.

use std::rc::Rc;

use gpui_kit::component::{
    Icon, IconName, InteractiveElementExt as _, Sizable as _, Size, TitleBar, h_flex, v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Decorations, FontWeight, IntoElement, MouseButton, RenderOnce, SharedString,
    Window, WindowControlArea, div, rems,
};

use crate::env::{Env, InputMode, WidthClass};
use crate::insets::Insets;
use crate::layers;
use crate::palette::ActivePalette;
use crate::scale::ActiveScale;

/// What a press in the title bar does.
type OnPress = Rc<dyn Fn(&mut Window, &mut App)>;

/// The search box a desktop's title bar holds.
struct Search {
    placeholder: SharedString,
    shortcut: Option<SharedString>,
    on_press: OnPress,
}

/// What a desktop's status bar says: what is true of the window on the
/// left, and on the right.
type Status = (AnyElement, Option<AnyElement>);

/// A page's title, subtitle and right-hand bar controls, extracted from a
/// [`crate::Screen`] via [`crate::Screen::into_page_header`] and placed in
/// [`AppFrame::page_header`].
pub struct PageHeader {
    pub(crate) title: SharedString,
    pub(crate) subtitle: Option<SharedString>,
    pub(crate) bar: Option<AnyElement>,
}

/// The frame of a window.
#[derive(IntoElement)]
pub struct AppFrame {
    title: SharedString,
    headline: Option<(SharedString, Option<SharedString>)>,
    bar: Option<AnyElement>,
    search: Option<Search>,
    search_bar: Option<AnyElement>,
    status: Option<Status>,
    content: Option<AnyElement>,
    edge_to_edge: bool,
    title_bar: bool,
}

impl AppFrame {
    /// How a window with a frame is opened: without the system's
    /// decorations, the frame draws the title bar.
    pub fn window_options() -> gpui_kit::WindowOptions {
        gpui_kit::component::TitleBar::window_options()
    }

    /// A frame whose title bar shows `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        AppFrame {
            title: title.into(),
            headline: None,
            bar: None,
            search: None,
            search_bar: None,
            status: None,
            content: None,
            edge_to_edge: false,
            title_bar: true,
        }
    }

    /// The page's title and what it is about, in the window's title bar: a
    /// **rich header**, Material's 64 px app bar used as the window's chrome.
    /// The application's tile stays at the left, the page's title and
    /// subtitle follow it on one line, and [`Self::bar`] holds the page's
    /// commands at the right, before the window's own controls. The page
    /// itself then draws no bar of its own ([`crate::Screen::header`]).
    ///
    /// A desktop only: a phone has the page's own top app bar.
    pub fn headline(
        mut self,
        title: impl Into<SharedString>,
        subtitle: impl Into<SharedString>,
    ) -> Self {
        let subtitle: SharedString = subtitle.into();
        let subtitle = (!subtitle.is_empty()).then_some(subtitle);
        self.headline = Some((title.into(), subtitle));
        self
    }

    /// Places a [`crate::Screen`]'s title, subtitle, status and commands in
    /// the window's 64 px Material 3 Expressive rich header across the full
    /// width of the window. Ignored on compact windows and touch devices,
    /// where the page draws its own top app bar.
    pub fn page_header(mut self, header: PageHeader) -> Self {
        self.headline = Some((header.title, header.subtitle));
        if let Some(bar) = header.bar {
            self.bar = Some(bar);
        }
        self
    }

    /// What the title bar holds after the title on a desktop: the window's
    /// commands. A phone has no title bar to hold it.
    pub fn bar(mut self, bar: impl IntoElement) -> Self {
        self.bar = Some(bar.into_any_element());
        self
    }

    /// A search box in the title bar, with the shortcut that opens it shown
    /// at its end: what a desktop's ⌘K is. `on_press` runs when it is
    /// pressed; a keyboard shortcut is the application's own binding.
    pub fn search(
        mut self,
        placeholder: impl Into<SharedString>,
        shortcut: Option<SharedString>,
        on_press: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.search = Some(Search {
            placeholder: placeholder.into(),
            shortcut,
            on_press: Rc::new(on_press),
        });
        self
    }

    /// A custom interactive search bar in the title bar's search slot (for
    /// example, a live search input). Shown when the window has room, keeping
    /// the frame's own height, typography, and window controls.
    pub fn search_bar(mut self, element: impl IntoElement) -> Self {
        self.search_bar = Some(element.into_any_element());
        self
    }

    /// The window's status bar, along the bottom: what is true of the window
    /// right now on the left (a selection, a count) and on the right (the
    /// zoom, a hint). A phone has the system's own bars instead.
    pub fn status_bar(mut self, left: impl IntoElement, right: Option<impl IntoElement>) -> Self {
        self.status = Some((
            left.into_any_element(),
            right.map(|right| right.into_any_element()),
        ));
        self
    }

    /// The window's content: usually [`crate::Destinations`] or a
    /// [`crate::Navigator`].
    pub fn child(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Whether the frame draws the window's title bar (the default). Off when
    /// the pages draw it themselves with `Screen::in_title_bar`.
    pub fn title_bar(mut self, title_bar: bool) -> Self {
        self.title_bar = title_bar;
        self
    }

    /// Says that the content keeps clear of the navigation bar and the
    /// keyboard itself, as [`crate::Destinations`] does. Without it the frame
    /// keeps the room at the bottom for them.
    pub fn edge_to_edge(mut self, edge_to_edge: bool) -> Self {
        self.edge_to_edge = edge_to_edge;
        self
    }
}

impl RenderOnce for AppFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = Env::of(window, cx);
        let insets = Insets::of(window);
        let palette = cx.palette();
        // A compact window leaves the page header to the page's own bar so
        // the title and primary action are never drawn twice.
        let headline = self.headline.filter(|_| env.width() != WidthClass::Compact);
        let rich = headline.is_some();
        let top: AnyElement = if !self.title_bar {
            // The pages draw the window's top themselves (`Screen::in_title_bar`).
            div().into_any_element()
        } else if env.input() == InputMode::Touch {
            // A phone's pages begin at the top of the window: their surface
            // fills the strip behind the status bar and their headers keep
            // clear of it themselves (see Screen's touch skin). A plain
            // spacer here would read as a gap above the header. A desktop
            // drawn in the touch skin is still a window: it keeps a strip for
            // the window controls, but not the rich header its page's app bar
            // would repeat.
            match gpui_kit::is_mobile() {
                true => div().into_any_element(),
                false => title_bar(div(), crate::scale::Scale::pointer().title_bar, window, cx),
            }
        } else {
            let content = title_bar_content(
                self.title,
                headline,
                self.bar,
                self.search,
                self.search_bar,
                env.width(),
                cx,
            );
            let height = if rich {
                cx.scale().bar
            } else {
                cx.scale().title_bar
            };
            title_bar(content, height, window, cx)
        };
        // A phone has the system's bars; a desktop's status bar is the
        // window's own, along the bottom of what it shows.
        let status = self
            .status
            .filter(|_| !gpui_kit::is_mobile())
            .map(|(left, right)| status_bar(left, right, cx));
        let bottom = if self.edge_to_edge {
            gpui_kit::Pixels::ZERO
        } else {
            insets.typing()
        };
        let frame = v_flex()
            .size_full()
            .relative()
            .bg(palette.surface)
            .text_color(palette.on_surface)
            .child(top)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .pb(bottom)
                    .children(self.content),
            )
            .children(status)
            .children(layers::render(window, cx));
        // The desktop names the weight its own text is drawn at; a frame with
        // nothing more to say about it is drawn at that weight, and every
        // part that does not choose one inherits it.
        match gpui_android_glue::desktop_text(cx).and_then(|text| text.weight) {
            Some(weight) => frame.font_weight(weight),
            None => frame,
        }
    }
}

/// Canonical Material 3 Expressive single-line desktop header typography:
/// title in `title-large` (regular weight, `on_surface`) beside an optional
/// subtitle in `body-small` (`on_surface_variant`), strictly centred on one
/// horizontal line. The subtitle has zero flex-basis (`flex_1`) so it always
/// truncates before the title does.
pub(crate) fn heading_row(
    title: SharedString,
    subtitle: Option<SharedString>,
    show_subtitle: bool,
    cx: &App,
) -> AnyElement {
    let (palette, scale) = (cx.palette(), cx.scale());
    let subtitle = subtitle.filter(|subtitle| show_subtitle && !subtitle.is_empty());
    h_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .items_center()
        .gap(scale.space_m)
        .overflow_hidden()
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_size(scale.title)
                .line_height(rems(1.75))
                .font_weight(FontWeight::NORMAL)
                .text_color(palette.on_surface)
                .child(title),
        )
        .children(subtitle.map(|subtitle| {
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(scale.small)
                .line_height(rems(1.))
                .font_weight(FontWeight::NORMAL)
                .text_color(palette.on_surface_variant)
                .child(subtitle)
        }))
        .into_any_element()
}

/// What a desktop's title bar holds: the application's tile, then the
/// page's title and subtitle (a rich header) or the application's name,
/// then the search box, then whatever the application put after them.
fn title_bar_content(
    title: SharedString,
    headline: Option<(SharedString, Option<SharedString>)>,
    bar: Option<AnyElement>,
    search: Option<Search>,
    search_bar: Option<AnyElement>,
    width: WidthClass,
    cx: &App,
) -> AnyElement {
    let (palette, scale) = (cx.palette(), cx.scale());
    let rich = headline.is_some();
    // What gives way in a narrow title bar is the page's words, never the
    // commands or the window's controls: the subtitle goes first, then the
    // title is cut. A search box that no longer fits is dropped whole.
    let roomy = width == WidthClass::Expanded;
    let tile = div()
        .flex_none()
        .size(gpui_kit::rems(if rich { 2. } else { 1.5 }))
        .rounded(scale.radius_chip)
        .bg(palette.primary)
        .text_color(palette.on_primary)
        .flex()
        .items_center()
        .justify_center()
        .text_size(if rich { scale.body } else { scale.small })
        .font_weight(FontWeight::MEDIUM)
        .child(title.chars().next().map(String::from).unwrap_or_default());
    let words = match headline {
        Some((title, subtitle)) => heading_row(title, subtitle, roomy, cx),
        None => div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_size(scale.label)
            .font_weight(FontWeight::MEDIUM)
            .child(title)
            .into_any_element(),
    };
    h_flex()
        .size_full()
        .min_w_0()
        .items_center()
        .overflow_hidden()
        .gap(scale.space_m)
        .child(tile)
        .child(words)
        .children(
            roomy
                .then_some(search_bar)
                .flatten()
                .map(|bar| div().flex_none().on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(bar)),
        )
        .children(
            roomy
                .then_some(search)
                .flatten()
                .map(|search| search_box(search, cx)),
        )
        .children(bar.map(|bar| {
            h_flex()
                .flex_none()
                .min_w_0()
                .items_center()
                .text_color(palette.on_surface_variant)
                .child(bar)
        }))
        .into_any_element()
}

/// A search box: a pill in the high container, its shortcut at the end.
fn search_box(search: Search, cx: &App) -> AnyElement {
    let (palette, scale) = (cx.palette(), cx.scale());
    let on_press = search.on_press.clone();
    div()
        .id("title-bar-search")
        .flex_none()
        .w(gpui_kit::rems(20.))
        .h(scale.control)
        .px(gpui_kit::rems(0.875))
        .gap(scale.space_s)
        .rounded_full()
        .bg(palette.surface_high)
        .text_color(palette.on_surface_variant)
        .text_size(scale.body)
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(move |style| style.bg(palette.surface_highest))
        .child(gpui_kit::component::Icon::new(gpui_kit::component::IconName::Search).small())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(search.placeholder),
        )
        .children(search.shortcut.map(|shortcut| {
            div()
                .flex_none()
                .px(gpui_kit::rems(0.375))
                .border_1()
                .border_color(palette.outline_variant)
                .rounded(scale.radius_field)
                .text_size(scale.small)
                .child(shortcut)
        }))
        .on_click(move |_, window, cx| on_press(window, cx))
        .into_any_element()
}

/// The status bar along the bottom of a desktop window: what is true of the
/// window right now, in the low container.
fn status_bar(left: AnyElement, right: Option<AnyElement>, cx: &App) -> AnyElement {
    let (palette, scale) = (cx.palette(), cx.scale());
    h_flex()
        .flex_none()
        .w_full()
        .h(scale.status_bar)
        .px(scale.space_m)
        .gap(scale.space_m)
        .bg(palette.surface_low)
        .text_color(palette.on_surface_variant)
        .text_size(scale.small)
        .child(left)
        .child(div().flex_1().min_w_0())
        .children(right)
        .into_any_element()
}

/// `content` in the window's title bar: Material's window chrome on a
/// desktop — the low container, no hairline, as tall as the scale says — and
/// a plain strip under the status bar on a phone, which has no window to
/// drag, minimise or close.
pub(crate) fn title_bar(
    content: impl IntoElement,
    height: gpui_kit::Rems,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let palette = cx.palette();
    let scale = cx.scale();
    if cfg!(target_os = "android") {
        let frame = gpui_android_glue::chrome::Frame {
            below_status_bar: true,
            ..Default::default()
        };
        return gpui_android_glue::chrome::title_frame(content, frame, cx);
    }
    // macOS keeps the system's traffic lights; the other desktop systems
    // get Material's own controls, with room between them and a round
    // hover state.
    if cfg!(target_os = "macos") {
        return TitleBar::new()
            .bg(palette.surface_low)
            .border_color(gpui_kit::transparent_black())
            .text_color(palette.on_surface)
            .h(height)
            .child(content)
            .into_any_element();
    }
    let is_client_decorated = matches!(window.window_decorations(), Decorations::Client { .. });
    let supported = window.window_controls();
    let state = window.use_state(cx, |_, _| BarDrag::default());
    let mut bar = h_flex()
        .id("material-title-bar")
        .h(height)
        .w_full()
        .flex_shrink_0()
        .items_center()
        .pl(scale.space_m)
        .pr(scale.space_s)
        .gap(rems(0.125))
        .bg(palette.surface_low)
        .text_color(palette.on_surface)
        .window_control_area(WindowControlArea::Drag)
        .on_double_click(|_, window, _| window.zoom_window())
        .on_mouse_down(
            MouseButton::Left,
            window.listener_for(&state, |state, _, _, _| state.should_move = true),
        )
        .on_mouse_up(
            MouseButton::Left,
            window.listener_for(&state, |state, _, _, _| state.should_move = false),
        )
        .on_mouse_down_out(window.listener_for(&state, |state, _, _, _| state.should_move = false))
        .on_mouse_move(window.listener_for(&state, |state, _, window, _| {
            if state.should_move {
                state.should_move = false;
                window.start_window_move();
            }
        }))
        .on_mouse_down(MouseButton::Right, |event, window, _| {
            window.show_window_menu(event.position)
        })
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .h_full()
                .items_center()
                .child(content),
        );
    if is_client_decorated {
        if supported.minimize {
            bar = bar.child(control(
                "window-minimize",
                IconName::WindowMinimize,
                false,
                WindowControlArea::Min,
                scale.control_large,
                cx,
                Rc::new(|window: &mut Window, _: &mut App| window.minimize_window()),
            ));
        }
        if supported.maximize {
            bar = bar.child(control(
                "window-maximize",
                if window.is_maximized() {
                    IconName::WindowRestore
                } else {
                    IconName::WindowMaximize
                },
                false,
                WindowControlArea::Max,
                scale.control_large,
                cx,
                Rc::new(|window: &mut Window, _: &mut App| window.zoom_window()),
            ));
        }
        bar = bar.child(control(
            "window-close",
            IconName::WindowClose,
            true,
            WindowControlArea::Close,
            scale.control_large,
            cx,
            Rc::new(|window: &mut Window, _: &mut App| window.remove_window()),
        ));
    }
    bar.into_any_element()
}

#[derive(Default)]
struct BarDrag {
    should_move: bool,
}

impl Render for BarDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// One of Material's window controls: a round target of the scale's large
/// control height, the icon in the middle, and a state layer on hover.
fn control(
    id: &'static str,
    icon: IconName,
    close: bool,
    area: WindowControlArea,
    size: gpui_kit::Rems,
    cx: &App,
    run: OnPress,
) -> AnyElement {
    let palette = cx.palette();
    let (hover, hover_fg) = match close {
        true => (palette.error, palette.on_error),
        false => (palette.hover, palette.on_surface),
    };
    div()
        .id(id)
        .flex_none()
        .size(size)
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .text_color(palette.on_surface_variant)
        .cursor_pointer()
        .hover(move |style| style.bg(hover).text_color(hover_fg))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .when(cfg!(target_os = "windows"), |control| {
            control.window_control_area(area)
        })
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            run(window, cx);
        })
        .child(Icon::new(icon).with_size(Size::Medium))
        .into_any_element()
}
