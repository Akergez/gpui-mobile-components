//! Commands behind a button: a toolbar's "More", a channel's menu, an
//! application's main menu.
//!
//! **Pointer**: the button opens a gpui-kit dropdown menu, the groups apart
//! by a separator, each command with its key binding and its check.
//! **Touch**: the button opens the commands as a sheet of rows
//! ([`Sheet::actions`]), destructive ones last.
//!
//! The button is a [`Command`] too: its icon, and its label as the tooltip
//! (or as the text, without an icon). What the button itself would do is
//! not run; it opens the menu.
//!
//! [`Menu::open_at`] opens commands where no button is: at the point a
//! right click landed on a link inside a message, once the text has said
//! which link it was. **Pointer**: a popup menu there, drawn by the
//! window's [`crate::AppFrame`], closed by a choice, a press outside or
//! Escape. **Touch**: the sheet of rows.

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::menu::PopupMenu;
use gpui_kit::component::{ActiveTheme as _, Icon, IconName, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, DismissEvent, Entity, Focusable as _, Hsla, Pixels, Point, RenderOnce,
    SharedString, Subscription, Window, anchored, deferred, div, rems,
};

use crate::command::{Command, in_offer_order};
use crate::env::{Env, InputMode, WidthClass, input_mode};
use crate::layers;
use crate::palette::ActivePalette;
use crate::scale::ActiveScale;
use crate::sheet::Sheet;

/// Commands offered from one button.
#[derive(Clone, IntoElement)]
pub struct Menu {
    button: Command,
    title: Option<SharedString>,
    groups: Vec<Vec<Command>>,
    choice: bool,
}

impl Menu {
    pub fn new(button: Command) -> Self {
        Menu {
            button,
            title: None,
            groups: vec![Vec::new()],
            choice: false,
        }
    }

    /// The menu is a choice, its button showing what is chosen: outlined,
    /// with a caret, so that it reads as something to change rather than
    /// as text. An integration's select, a form's field of a few options.
    pub fn choice(mut self) -> Self {
        self.choice = true;
        self
    }

    /// What the sheet says over the commands, on a phone.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn command(mut self, command: Command) -> Self {
        self.groups
            .last_mut()
            .expect("there is always a group")
            .push(command);
        self
    }

    pub fn commands(mut self, commands: impl IntoIterator<Item = Command>) -> Self {
        self.groups
            .last_mut()
            .expect("there is always a group")
            .extend(commands);
        self
    }

    /// Starts a new group: what follows is set apart in the menu.
    pub fn separator(mut self) -> Self {
        if self.groups.last().is_some_and(|group| !group.is_empty()) {
            self.groups.push(Vec::new());
        }
        self
    }

    /// Opens `commands` at `position`, in window coordinates: a menu for a
    /// point where there is no button. The focus goes back where it was
    /// once it closes.
    pub fn open_at(
        title: Option<SharedString>,
        commands: Vec<Command>,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        Self::open_groups(title, vec![commands], position, window, cx);
    }

    /// Opens the menu's groups at a point, a separator between them.
    fn open_groups(
        title: Option<SharedString>,
        groups: Vec<Vec<Command>>,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if input_mode(cx) == InputMode::Touch {
            let commands: Vec<Command> = groups.into_iter().flatten().collect();
            Sheet::actions(title, commands, window, cx);
            return;
        }
        let back = window.focused(cx);
        let groups: Vec<Vec<Command>> = groups
            .into_iter()
            .map(|group| in_offer_order(&group))
            .filter(|group| !group.is_empty())
            .collect();
        let min_w = crate::kit::menu_width(cx);
        let shortcuts = back.clone();
        let menu = PopupMenu::build(window, cx, move |menu, window, _cx| {
            let menu = match back.clone() {
                Some(back) => menu.action_context(back),
                None => menu,
            };
            let mut menu = menu.min_w(min_w);
            for (index, group) in groups.iter().enumerate() {
                if index > 0 {
                    menu = menu.separator();
                }
                menu = group.iter().fold(menu, |menu, command| {
                    command.add_to_material(menu, shortcuts.as_ref(), window)
                });
            }
            menu
        });
        let window_id = window.window_handle().window_id();
        let dismiss = window.subscribe(&menu, cx, move |_, _: &DismissEvent, _, cx| {
            layers::remove_menu(window_id, cx);
        });
        // Focused, so that Escape and the arrow keys reach it.
        menu.focus_handle(cx).focus(window, cx);
        layers::set_menu(
            window,
            FloatingMenu {
                position,
                menu,
                surface: cx.palette().surface_container,
                corner: cx.scale().radius_field.to_pixels(cx.theme().font_size),
                _dismiss: dismiss,
            },
            cx,
        );
    }

    /// Whether a menu [`Menu::open_at`] opened is up in `window`.
    pub fn is_open_at(window: &Window, cx: &App) -> bool {
        layers::has_menu(window, cx)
    }

    fn all(&self) -> Vec<Command> {
        self.groups.iter().flatten().cloned().collect()
    }

    /// Opens the commands as the touch skin does: a sheet of rows.
    pub(crate) fn open_sheet(&self, window: &mut Window, cx: &mut App) {
        Sheet::actions(self.title.clone(), self.all(), window, cx);
    }

    /// The button as a line of text rather than as a button: its icon, what
    /// is chosen and a caret, no outline; `on_press` answers it. A root
    /// page's switcher under its large title, where an outlined button would
    /// be a second heading.
    pub(crate) fn quiet_line(
        &self,
        on_press: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        quiet(&self.button, on_press, window, cx)
    }

    /// Gives the menu's button work of its own, for a split button's leading
    /// half: the caret still opens the menu, but the segment does this.
    pub fn button_action(mut self, action: impl gpui_kit::Action, disabled: bool) -> Self {
        self.button = self.button.action(action).disabled(disabled);
        self
    }

    /// The button's id and label: what a quiet line shows.
    pub(crate) fn button(&self) -> &Command {
        &self.button
    }

    /// What a button group needs to draw this menu as a split button: the
    /// segment's own command, the sheet's title and every command behind the
    /// caret.
    pub(crate) fn split_parts(&self) -> (Command, Option<SharedString>, Vec<Command>) {
        (self.button.clone(), self.title.clone(), self.all())
    }
}

impl RenderOnce for Menu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = Env::of(window, cx);
        let choice = self.choice;
        let drawn = |button: &Command| match button.icon_ref() {
            // A choice says what is chosen while there is room for its words;
            // in a narrow bar it is the icon, its label in the tooltip.
            _ if choice && (env.width() == WidthClass::Expanded || button.icon_ref().is_none()) => {
                button.button(env, cx).outline().dropdown_caret(true)
            }
            Some(_) => button.icon_button(env, cx),
            None => button.button(env, cx).ghost(),
        };
        if env.is_touch() {
            let (title, commands) = (self.title.clone(), self.all());
            let opens = self.button.clone().on_trigger(move |window, cx| {
                Sheet::actions(title.clone(), commands.clone(), window, cx)
            });
            return drawn(&opens).into_any_element();
        }
        let (title, groups) = (self.title.clone(), self.groups.clone());
        drawn(&self.button)
            .on_click(move |event, window, cx| {
                Self::open_groups(title.clone(), groups.clone(), event.position(), window, cx);
            })
            .into_any_element()
    }
}

/// `button` as a line of text that opens its menu: the icon and the label in
/// the secondary text colour, a caret after them, as tall as two lines of
/// small text: the line under a title, not a control beside it. Its text
/// starts at its own edge, on the spine of the title above it.
fn quiet(
    button: &Command,
    on_press: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let scale = cx.scale();
    let palette = cx.palette();
    crate::prim::key_pressable(button.id().clone(), window, cx)
        .flex()
        .flex_row()
        .items_center()
        .gap(scale.space_xs)
        .h(scale.space_xl)
        .max_w_full()
        .min_w_0()
        .text_size(scale.body)
        .text_color(palette.on_surface_variant)
        .children(
            button
                .icon_ref()
                .cloned()
                .map(|icon| icon.small().flex_none()),
        )
        .child(div().truncate().min_w_0().child(button.label().clone()))
        .child(Icon::new(IconName::ChevronDown).xsmall().flex_none())
        .on_click(move |_, window, cx| on_press(window, cx))
        .test_support()
        .into_any_element()
}

/// A menu [`Menu::open_at`] opened, where it was asked for.
pub(crate) struct FloatingMenu {
    position: Point<Pixels>,
    menu: Entity<PopupMenu>,
    /// The menu's own toned surface behind the toolkit's, and its
    /// elevation — ELEV[2] in the design kit. Only this menu is shaped this
    /// way, not the tooltips that read the theme.
    surface: Hsla,
    corner: Pixels,
    _dismiss: Subscription,
}

impl FloatingMenu {
    /// Over everything else in `window`, at its point.
    pub(crate) fn render(&self, window: &Window) -> AnyElement {
        let size = window.bounds().size;
        deferred(
            anchored().child(
                div()
                    .w(size.width)
                    .h(size.height)
                    // What is under it must not scroll away from the point
                    // the menu is about.
                    .on_scroll_wheel(|_, _, cx| cx.stop_propagation())
                    .child(
                        anchored()
                            .position(self.position)
                            .snap_to_window_with_margin(rems(0.5).to_pixels(window.rem_size()))
                            .child(
                                div()
                                    .rounded(self.corner)
                                    .bg(self.surface)
                                    .shadow_md()
                                    .overflow_hidden()
                                    .child(self.menu.clone()),
                            ),
                    ),
            ),
        )
        .with_priority(gpui_kit::base::POPUP_PRIORITY)
        .into_any_element()
    }
}
