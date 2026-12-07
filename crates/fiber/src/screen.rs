//! A page: a title, the way up, the page's commands and its content.
//!
//! **Pointer**: a toolbar row. The title and the subtitle share one line,
//! the commands are buttons with labels while the window is wide enough and
//! icons with tooltips when it is not, the rare ones are under a "⋯" menu,
//! and the primary command is the primary button at the end.
//!
//! **Touch**: a Material top app bar. The title is over the subtitle, at
//! most two commands are icons, the rest are in a sheet behind "⋮", and the
//! primary command is a floating action button over the content's corner,
//! its icon alone. A root page has the large title. The page's secondary
//! command is Material's small FAB, stacked over the primary one.
//!
//! The content is the page's one vertical scroll area, which the screen
//! owns: locked to its axis for a finger. A page that scrolls in its own way
//! (a feed, a virtual list) says [`Screen::scrolls`] `false` and fills the
//! space it is given.

use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::{ActiveTheme, Icon, IconName, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, ElementId, FontWeight, RenderOnce, SharedString, Window, div};

use crate::command::{Command, CommandRole};
use crate::env::{Env, InputMode, WidthClass};
use crate::frame::PageHeader;
use crate::list::Signal;
use crate::menu::Menu;
use crate::palette::ActivePalette;
use crate::scale::ActiveScale;
use crate::sheet::Sheet;
use crate::touch;

type Up = Rc<dyn Fn(&mut Window, &mut App)>;

/// A page with a title and commands.
#[derive(IntoElement)]
pub struct Screen {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    status: Option<(SharedString, Signal)>,
    up: Option<Up>,
    root: bool,
    commands: Vec<Command>,
    secondary: Option<Command>,
    banner: Option<AnyElement>,
    switcher: Option<crate::Menu>,
    content: Option<AnyElement>,
    scrolls: bool,
    column: bool,
    in_title_bar: bool,
    header: bool,
}

impl Screen {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Screen {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            status: None,
            up: None,
            root: false,
            commands: Vec::new(),
            secondary: None,
            banner: None,
            switcher: None,
            content: None,
            scrolls: true,
            column: false,
            in_title_bar: false,
            header: true,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// What the page's subject is doing now, as a short word: "Needs you",
    /// "Working". **Pointer**: a tinted pill after the title, with the
    /// signal's dot or spinner. **Touch**: not shown; a phone's bar has no
    /// room, and the page itself says it (the question's card, the stop
    /// button).
    pub fn status(mut self, status: Option<(SharedString, Signal)>) -> Self {
        self.status = status;
        self
    }

    /// The way up, when there is one: [`crate::Page::up`] gives it inside a
    /// [`crate::Navigator`]. Drawn as an arrow before the title.
    pub fn up(mut self, up: Option<crate::command::Handler>) -> Self {
        self.up = up;
        self
    }

    /// Takes what the [`crate::Navigator`] says about the page: its way up,
    /// and whether it is a column beside another (where commands are icons,
    /// there being no room for labels).
    pub fn page(mut self, page: &crate::Page) -> Self {
        self.up = page.up();
        self.column = page.is_column();
        self
    }

    /// Draws the page's bar as the window's title bar, as aiddiction does:
    /// one row with the window's controls, rather than a title bar and the
    /// page's bar under it. Use it with `AppFrame::title_bar(false)`. Not for
    /// a page shown as a column (its bar stays in the column), and a phone's
    /// touch skin keeps its app bar under the status bar.
    pub fn in_title_bar(mut self, in_title_bar: bool) -> Self {
        self.in_title_bar = in_title_bar;
        self
    }

    /// Whether the page draws a bar of its own (the default). Off when the
    /// window's header already says what the page is (`AppFrame::headline`):
    /// the page then begins with its content, and its commands belong to the
    /// header's [`crate::ButtonGroup`] rather than to a bar said twice.
    ///
    /// A desktop only: a phone's page keeps its own top app bar.
    pub fn header(mut self, header: bool) -> Self {
        self.header = header;
        self
    }
    /// Extracts this screen's desktop rich header (title, subtitle, status,
    /// switcher and commands) for [`crate::AppFrame::page_header`], so the
    /// window's 64 px bar strictly owns the header across the entire window.
    pub fn into_page_header(mut self, window: &mut Window, cx: &mut App) -> PageHeader {
        let env = Env::of(window, cx);
        let bar = self.render_pointer_controls(env, cx);
        PageHeader {
            title: self.title,
            subtitle: self.subtitle,
            bar,
        }
    }

    /// A section's first page: the large title on a phone.
    pub fn root(mut self, root: bool) -> Self {
        self.root = root;
        self
    }

    /// Adds a command. The one marked [`Command::primary`] becomes the
    /// primary button or the FAB; [`Command::overflow`] ones start in the
    /// menu.
    pub fn command(mut self, command: Command) -> Self {
        self.commands.push(command);
        self
    }

    pub fn commands(mut self, commands: impl IntoIterator<Item = Command>) -> Self {
        self.commands.extend(commands);
        self
    }

    /// The page's second action. **Touch**: Material's small FAB, stacked
    /// over the primary one in the content's corner. **Pointer**: an
    /// ordinary command button beside the others.
    pub fn secondary(mut self, command: Command) -> Self {
        self.secondary = Some(command);
        self
    }

    /// A standing state of the page under the bar: a [`crate::Banner`].
    pub fn banner(mut self, banner: Option<impl IntoElement>) -> Self {
        self.banner = banner.map(|banner| banner.into_any_element());
        self
    }

    /// What the page is about, and the way to another: an account, a
    /// workspace, as a [`crate::Menu`] that is a `choice`. **Pointer**: in
    /// the bar after the title. **Touch**: under a root page's large title, a
    /// line of text with a caret on the title's edge; in the app bar after
    /// the title otherwise.
    pub fn switcher(mut self, switcher: crate::Menu) -> Self {
        self.switcher = Some(switcher);
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Whether the screen puts the content in its scroll area (the default),
    /// or the content fills the page and scrolls itself.
    pub fn scrolls(mut self, scrolls: bool) -> Self {
        self.scrolls = scrolls;
        self
    }

    fn split(&self) -> (Option<Command>, Vec<Command>, Vec<Command>) {
        let primary = self
            .commands
            .iter()
            .find(|c| c.role() == CommandRole::Primary)
            .cloned();
        let (overflow, shown): (Vec<_>, Vec<_>) = self
            .commands
            .iter()
            .filter(|c| c.role() != CommandRole::Primary)
            .cloned()
            .partition(|c| matches!(c.role(), CommandRole::Overflow | CommandRole::Destructive));
        (primary, shown, overflow)
    }

    fn render_content(&mut self, env: Env) -> AnyElement {
        let content = self
            .content
            .take()
            .unwrap_or_else(|| div().into_any_element());
        if self.scrolls {
            touch::scroll_y((self.id.clone(), "content"), env, content)
        } else {
            div().size_full().child(content).into_any_element()
        }
    }

    fn render_pointer(mut self, env: Env, window: &mut Window, cx: &mut App) -> AnyElement {
        let content = self.render_content(env);
        // The window's header speaks for the page: the page begins with its
        // content, and its commands are in the header's group.
        if !self.header {
            return v_flex()
                .size_full()
                .children(self.banner)
                .child(div().flex_1().min_h_0().child(content))
                .into_any_element();
        }
        let bar = self.render_pointer_header(env, window, cx);
        v_flex()
            .size_full()
            .child(bar)
            .children(self.banner)
            .child(div().flex_1().min_h_0().child(content))
            .into_any_element()
    }

    /// The right-hand side of a desktop header: switcher, status pill,
    /// page commands, primary action, and overflow menu.
    fn render_pointer_controls(&mut self, env: Env, cx: &App) -> Option<AnyElement> {
        let scale = cx.scale();
        let (primary, mut shown, overflow) = self.split();
        if let Some(secondary) = self.secondary.take() {
            shown.insert(0, secondary);
        }
        let roomy = env.width() == WidthClass::Expanded && !self.column;
        let more = (!overflow.is_empty()).then(|| {
            let overflow = overflow.clone();
            crate::kit::icon_button("more", Icon::new(IconName::Ellipsis), env, cx)
                .tooltip("More")
                .on_click(move |event, window, cx| {
                    Menu::open_at(None, overflow.clone(), event.position(), window, cx);
                })
        });
        let status = self.status.clone().map(|(label, signal)| {
            let tint = match signal {
                Signal::Waiting(tone) => tone.color(cx),
                Signal::Busy | Signal::New => cx.theme().primary,
            };
            let mark = match signal {
                Signal::Busy => gpui_kit::component::spinner::Spinner::new()
                    .xsmall()
                    .into_any_element(),
                _ => div()
                    .size(gpui_kit::rems(0.5))
                    .rounded_full()
                    .bg(tint)
                    .into_any_element(),
            };
            h_flex()
                .flex_none()
                .gap_1p5()
                .h(scale.control)
                .px_2p5()
                .rounded_full()
                .bg(tint.opacity(0.14))
                .text_color(tint)
                .text_size(scale.small)
                .font_weight(FontWeight::MEDIUM)
                .child(mark)
                .child(label)
        });
        let switcher = self.switcher.take();
        if switcher.is_none()
            && status.is_none()
            && shown.is_empty()
            && primary.is_none()
            && more.is_none()
        {
            return None;
        }
        Some(
            h_flex()
                .flex_none()
                .items_center()
                .gap_2()
                .children(switcher.map(|switcher| div().flex_none().child(switcher)))
                .children(status)
                .children(shown.iter().map(|command| {
                    div().flex_none().child(if roomy {
                        command.button(env, cx).into_any_element()
                    } else {
                        command.icon_button(env, cx).into_any_element()
                    })
                }))
                .children(primary.map(|command| {
                    div().flex_none().child(if roomy {
                        command.button(env, cx).into_any_element()
                    } else {
                        command.icon_button(env, cx).primary().into_any_element()
                    })
                }))
                .children(more.map(|more| div().flex_none().child(more)))
                .into_any_element(),
        )
    }

    fn render_pointer_header(&mut self, env: Env, window: &mut Window, cx: &mut App) -> AnyElement {
        let palette = cx.palette();
        let scale = cx.scale();
        let roomy = env.width() == WidthClass::Expanded && !self.column;
        let up = self.up.clone().map(|up| {
            crate::kit::icon_button("up", Icon::new(IconName::ArrowLeft), env, cx)
                .tooltip("Back")
                .on_click(move |_, window, cx| up(window, cx))
        });
        let controls = self.render_pointer_controls(env, cx);
        let in_title_bar = self.in_title_bar && !self.column;
        let beside_title_bar = self.in_title_bar && self.column;
        let heading = crate::frame::heading_row(
            self.title.clone(),
            self.subtitle.clone(),
            roomy || !self.column,
            cx,
        );
        let bar = h_flex()
            .flex_none()
            .items_center()
            .when(!in_title_bar && !beside_title_bar, |bar| {
                bar.h(scale.bar).px_3()
            })
            .when(beside_title_bar, |bar| {
                bar.h(scale.title_bar).pl_3().pr_1().bg(palette.surface_low)
            })
            .when(in_title_bar, |bar| bar.size_full().pr_2())
            .gap_2()
            .children(up)
            .child(heading)
            .children(controls);
        if in_title_bar {
            title_bar(bar, window, cx)
        } else {
            bar.into_any_element()
        }
    }

    fn render_touch(mut self, env: Env, window: &mut Window, cx: &mut App) -> AnyElement {
        let palette = cx.palette();
        let scale = cx.scale();
        // The page begins at the top of the window: the frame leaves no room
        // for the status bar, the page's own surface fills the strip behind
        // it, and the header starts under the bar's transparent area.
        let top = crate::insets::Insets::of(window).top;
        let (primary, mut shown, mut overflow) = self.split();
        // Two icons fit beside the title; the rest go behind "⋮".
        if shown.len() > 2 {
            overflow.splice(0..0, shown.split_off(2));
        }
        let large = self.root && self.up.is_none();
        let switcher = self.switcher.take();
        // The header stays put while the content scrolls: a cached part,
        // drawn again only when what it shows changes.
        let look = HeaderLook {
            title: self.title.clone(),
            subtitle: self.subtitle.clone(),
            large,
            up: self.up.is_some(),
            shown: shown.iter().map(CommandLook::of).collect(),
            more: !overflow.is_empty(),
            switcher: switcher.as_ref().map(|menu| CommandLook::of(menu.button())),
            palette,
            scale: scale.clone(),
            input: env.input(),
        };
        let height = if large {
            let mut height = scale.target.0 + scale.space_s.0;
            if self.subtitle.is_some() {
                height += SUBTITLE_LINE;
            }
            if switcher.is_some() {
                height += scale.space_xl.0;
            }
            gpui_kit::rems(height)
        } else {
            scale.bar
        };
        let handlers = HeaderHandlers {
            shown,
            overflow,
            up: self.up.clone(),
            switcher,
            env,
        };
        let style = gpui_kit::StyleRefinement::default()
            .flex_none()
            .w_full()
            .h(height);
        let header = crate::cache::part(
            (self.id.clone(), "header"),
            look,
            handlers,
            draw_header,
            style,
            window,
            cx,
        );
        let primary_fab = primary.map(|command| fab(&command, cx));
        let small_fab = self.secondary.take().map(|command| small_fab(&command, cx));
        // Material stacks the small FAB over the regular one, both on the
        // content's right corner, one above the other.
        let fabs = (primary_fab.is_some() || small_fab.is_some()).then(|| {
            div()
                .absolute()
                .right_4()
                .bottom_4()
                .flex()
                .flex_col()
                .items_end()
                .gap_4()
                .occlude()
                .children(small_fab)
                .children(primary_fab)
                .into_any_element()
        });
        let content = self.render_content(env);
        // A desktop window drawn in the touch skin (a preview) still needs its
        // controls; a phone has none.
        let chrome = (self.in_title_bar && !self.column && !gpui_kit::is_mobile())
            .then(|| title_bar(div(), window, cx));
        v_flex()
            .size_full()
            .pt(top)
            .children(chrome)
            .bg(palette.surface)
            .text_color(palette.on_surface)
            .child(header)
            .children(self.banner)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .child(content)
                    .children(fabs),
            )
            .into_any_element()
    }
}

/// `content` in the window's title bar: the window chrome of the skin.
fn title_bar(content: impl IntoElement, window: &mut Window, cx: &mut App) -> AnyElement {
    crate::frame::title_bar(content, cx.scale().title_bar, window, cx)
}

/// The floating action button: the container colour of Material's FAB,
/// 56 dp, 16 dp from the corner. Its icon alone; the label only when it has
/// no icon.
fn fab(command: &Command, cx: &App) -> AnyElement {
    let palette = cx.palette();
    let scale = cx.scale();
    let chosen = command.clone();
    let icon = command.icon_ref().cloned();
    let labelled = icon.is_none();
    div()
        .id(command.id().clone())
        .h(scale.fab)
        .min_w(scale.fab)
        // A FAB is a square with its icon in the middle of it: the padding
        // and the gap are for a label, which is the one thing that widens it.
        .when(labelled, |fab| fab.px_4().gap_3())
        .flex()
        .items_center()
        .justify_center()
        .rounded(scale.radius_fab)
        .bg(palette.primary_container)
        .text_color(palette.on_primary_container)
        .shadow_lg()
        .cursor_pointer()
        // It lies over the content, and a press on it is its alone: the row
        // under it must not open too.
        .occlude()
        .when(command.is_disabled(), |fab| fab.opacity(0.4))
        .active(move |style| style.opacity(0.88))
        .children(icon.map(|icon| icon.large()))
        .when(labelled, |fab| {
            fab.child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(command.label().clone()),
            )
        })
        .on_click(move |_, window, cx| chosen.run(window, cx))
        .test_support()
        .into_any_element()
}

/// Material's small floating action button: 40 dp over the regular one in
/// the secondary container colour, for the page's second action. Its icon
/// alone; the label only when it has no icon.
fn small_fab(command: &Command, cx: &App) -> AnyElement {
    let palette = cx.palette();
    let scale = cx.scale();
    let chosen = command.clone();
    let icon = command.icon_ref().cloned();
    let labelled = icon.is_none();
    div()
        .id(command.id().clone())
        .h(scale.fab_small)
        .min_w(scale.fab_small)
        // Square, as the regular one: its icon alone leaves it its height
        // wide, and only a label makes it wider.
        .when(labelled, |fab| fab.px_3().gap_2())
        .flex()
        .items_center()
        .justify_center()
        .rounded(scale.radius_container)
        .bg(palette.secondary_container)
        .text_color(palette.on_secondary_container)
        .shadow_md()
        .cursor_pointer()
        .occlude()
        .when(command.is_disabled(), |fab| fab.opacity(0.4))
        .active(move |style| style.opacity(0.88))
        .children(icon.map(|icon| icon.large()))
        .when(labelled, |fab| {
            fab.child(
                div()
                    .text_size(scale.small)
                    .font_weight(FontWeight::MEDIUM)
                    .child(command.label().clone()),
            )
        })
        .on_click(move |_, window, cx| chosen.run(window, cx))
        .test_support()
        .into_any_element()
}

impl RenderOnce for Screen {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = Env::of(window, cx);
        match env.input() {
            InputMode::Pointer => self.render_pointer(env, window, cx),
            InputMode::Touch => self.render_touch(env, window, cx),
        }
    }
}

/// The line a root page's subtitle takes, in rems: fixed, so that the cached
/// header's height is known before it is drawn.
const SUBTITLE_LINE: f32 = 1.25;

/// What a command looks like in the header; see [`crate::cache`].
#[derive(PartialEq)]
struct CommandLook {
    id: ElementId,
    label: SharedString,
    disabled: bool,
    checked: Option<bool>,
}

impl CommandLook {
    fn of(command: &Command) -> Self {
        CommandLook {
            id: command.id().clone(),
            label: command.label().clone(),
            disabled: command.is_disabled(),
            checked: command.is_checked(),
        }
    }
}

/// What a touch page's header shows.
#[derive(PartialEq)]
struct HeaderLook {
    title: SharedString,
    subtitle: Option<SharedString>,
    large: bool,
    up: bool,
    shown: Vec<CommandLook>,
    more: bool,
    switcher: Option<CommandLook>,
    palette: crate::palette::Palette,
    scale: crate::scale::Scale,
    input: InputMode,
}

struct HeaderHandlers {
    shown: Vec<Command>,
    overflow: Vec<Command>,
    up: Option<Up>,
    switcher: Option<crate::Menu>,
    env: Env,
}

type HeaderPart = crate::cache::Part<HeaderLook, HeaderHandlers>;

/// What a press in the header does, taken from the latest handlers.
type Press = Box<dyn FnOnce(&mut Window, &mut App)>;

/// Runs `with` on the header's handlers as of the frame of the press.
fn latest(
    header: &gpui_kit::WeakEntity<HeaderPart>,
    cx: &App,
    with: impl FnOnce(&HeaderHandlers) -> Option<Press>,
) -> Option<Press> {
    header
        .upgrade()
        .and_then(|header| header.read(cx).handlers().and_then(with))
}

fn draw_header(
    look: &HeaderLook,
    handlers: &HeaderHandlers,
    window: &mut Window,
    cx: &mut gpui_kit::Context<HeaderPart>,
) -> AnyElement {
    let (palette, scale, env) = (look.palette, &look.scale, handlers.env);
    let this = cx.entity().downgrade();
    let up = look.up.then(|| {
        let this = this.clone();
        crate::kit::icon_button("up", Icon::new(IconName::ArrowLeft), handlers.env, cx)
            .accessibility_label("Back")
            .on_click(move |_, window, cx| {
                let up = latest(&this, cx, |h| {
                    h.up.clone()
                        .map(|up| Box::new(move |w: &mut Window, cx: &mut App| up(w, cx)) as Box<_>)
                });
                if let Some(up) = up {
                    up(window, cx);
                }
            })
    });
    let more = look.more.then(|| {
        let (this, title) = (this.clone(), look.title.clone());
        crate::kit::icon_button(
            "more",
            Icon::new(IconName::EllipsisVertical),
            handlers.env,
            cx,
        )
        .accessibility_label("More")
        .on_click(move |_, window, cx| {
            let title = title.clone();
            let open = latest(&this, cx, |h| {
                let overflow = h.overflow.clone();
                Some(Box::new(move |w: &mut Window, cx: &mut App| {
                    Sheet::actions(Some(title), overflow, w, cx)
                }) as Box<_>)
            });
            if let Some(open) = open {
                open(window, cx);
            }
        })
    });
    // Built now, not lazily: the buttons read the theme and the scale, and a
    // lazy iterator would hold that borrow while the switcher asks for `cx`.
    let shown: Vec<_> = handlers
        .shown
        .iter()
        .map(|command| {
            let (this, id) = (this.clone(), command.id().clone());
            command.icon_button(env, cx).on_click(move |_, window, cx| {
                let run = latest(&this, cx, |h| {
                    h.shown.iter().find(|c| *c.id() == id).cloned().map(|c| {
                        Box::new(move |w: &mut Window, cx: &mut App| c.run(w, cx)) as Box<_>
                    })
                });
                if let Some(run) = run {
                    run(window, cx);
                }
            })
        })
        .collect();
    let switcher = handlers
        .switcher
        .as_ref()
        .filter(|_| look.large)
        .map(|menu| {
            let this = this.clone();
            menu.quiet_line(
                move |window, cx| {
                    let open = latest(&this, cx, |h| {
                        h.switcher.as_ref().map(|menu| {
                            let menu = menu.clone();
                            Box::new(move |w: &mut Window, cx: &mut App| menu.open_sheet(w, cx))
                                as Box<_>
                        })
                    });
                    if let Some(open) = open {
                        open(window, cx);
                    }
                },
                window,
                cx,
            )
        });
    // A root page's header is the large title with its actions beside it,
    // on one centre line in a row as tall as a target: a separate bar above
    // it would stand empty but for its icons and push the title down below
    // the screen's top. The subtitle and the switcher follow on the title's
    // edge.
    if look.large {
        return v_flex()
            .size_full()
            .pl_4()
            .pr_1()
            .pb(scale.space_s)
            .child(
                h_flex()
                    .h(scale.target)
                    .gap_1()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(scale.title_root)
                            .child(look.title.clone()),
                    )
                    .children(shown)
                    .children(more),
            )
            .children(look.subtitle.clone().map(|subtitle| {
                div()
                    .h(gpui_kit::rems(SUBTITLE_LINE))
                    .line_height(gpui_kit::rems(SUBTITLE_LINE))
                    .pr_3()
                    .truncate()
                    .text_size(scale.small)
                    .text_color(palette.on_surface_variant)
                    .child(subtitle)
            }))
            .children(switcher.map(|switcher| h_flex().pr_3().min_w_0().child(switcher)))
            .into_any_element();
    }
    let heading = v_flex()
        .flex_1()
        .min_w_0()
        .when(!look.up, |heading| heading.pl_4())
        .child(
            div()
                .truncate()
                .text_size(scale.title)
                .child(look.title.clone()),
        )
        .children(look.subtitle.clone().map(|subtitle| {
            div()
                .truncate()
                .text_size(scale.small)
                .text_color(palette.on_surface_variant)
                .child(subtitle)
        }));
    h_flex()
        .size_full()
        .px_1()
        .gap_1()
        .children(up)
        .child(heading)
        // In the app bar the switcher is the menu's own button.
        .children(
            handlers
                .switcher
                .clone()
                .map(|menu| div().flex_none().min_w_0().overflow_hidden().child(menu)),
        )
        .children(shown)
        .children(more)
        .into_any_element()
}
