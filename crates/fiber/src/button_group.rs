//! Related actions strung together: what a page offers beside its title.
//!
//! Material's **standard button group**: tonal segments at the skin's
//! control height (40 px under a pointer, 48 dp under a finger), 12 dp
//! apart, the icon ones as wide as they are tall. A split button is the
//! group's connected case: one pill, a command that runs, a 1 by 20 dp
//! divider, and a caret onto the menu of what it can also do.
//!
//! The group is the system's way of saying "these belong to one another":
//! [Sync], [Settings] and the account they act on read as one instrument,
//! not as three buttons that happen to be near each other. Use it in a
//! [`crate::Screen`]'s bar or in the window's header; for the page's one
//! primary action use a single [`Command`], which is filled, not tonal.
//!
//! Commands carry their own work, so a segment, its key binding and its
//! menu item cannot disagree.

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{Disableable, Icon, IconName, Sizable as _, Size, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, ElementId, Pixels, RenderOnce, SharedString, Window, div, rems};

use crate::command::Command;
use crate::env::{Env, WidthClass};
use crate::menu::Menu;
use crate::palette::ActivePalette;
use crate::scale::ActiveScale;

#[derive(IntoElement)]
pub struct ButtonGroup {
    id: ElementId,
    segments: Vec<Segment>,
}

enum Segment {
    Action {
        command: Command,
        icon_only: bool,
    },
    Menu {
        command: Command,
        title: Option<SharedString>,
        commands: Vec<Command>,
    },
    Split {
        command: Command,
        title: Option<SharedString>,
        commands: Vec<Command>,
    },
}

impl ButtonGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        ButtonGroup {
            id: id.into(),
            segments: Vec::new(),
        }
    }

    /// A command with its label (and its icon, when it has one).
    pub fn command(mut self, command: Command) -> Self {
        self.segments.push(Segment::Action {
            command,
            icon_only: false,
        });
        self
    }

    /// A command as its icon alone, its label in the tooltip: what a group
    /// of instruments looks like (sync, settings).
    pub fn icon(mut self, command: Command) -> Self {
        self.segments.push(Segment::Action {
            command,
            icon_only: true,
        });
        self
    }

    /// A command as its icon, opening `menu`: the rarer commands of a page,
    /// set behind a "More".
    pub fn menu(mut self, menu: Menu) -> Self {
        let (command, title, commands) = menu.split_parts();
        self.segments.push(Segment::Menu {
            command,
            title,
            commands,
        });
        self
    }

    /// A menu as a split button: the leading half runs the menu's command,
    /// the caret opens the rest. The command carries its own work; a menu
    /// that is only a choice is [`Self::menu`], whose single segment opens
    /// it.
    pub fn split(mut self, menu: Menu) -> Self {
        let (command, title, commands) = menu.split_parts();
        self.segments.push(Segment::Split {
            command,
            title,
            commands,
        });
        self
    }
}

impl RenderOnce for ButtonGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let env = Env::of(window, cx);
        let scale = cx.scale();
        let palette = cx.palette();
        // Material's standard group: the large control height under a pointer,
        // at least a finger's target under a finger.
        let height = if env.is_touch() {
            scale.target
        } else {
            rems(scale.control_large.0 * 0.85)
        };
        let pill = height.to_pixels(cx.theme().font_size);
        // A narrow window has room for the instruments, not for their words:
        // what has an icon is drawn as one, as wide as it is tall.
        let roomy = env.width() == WidthClass::Expanded;
        let segment = move |button: Button, icon_only: bool| {
            let button = button.h(height);
            let button = if icon_only {
                button.w(height).px_0()
            } else {
                button.px(scale.space_l)
            };
            button.into_any_element()
        };

        let segments = self.segments.into_iter().map(|item| match item {
            Segment::Action { command, icon_only } => {
                let icon_only = (icon_only || !roomy) && command.icon_ref().is_some();
                segment(command.segment(cx, icon_only), icon_only)
            }
            Segment::Menu {
                command,
                title,
                commands,
            } => {
                let label = command.button_label();
                let icon = command.icon_ref().cloned();
                let icon_only = !roomy && icon.is_some();
                let mut button = crate::kit::tonal_button(command.id().clone(), cx)
                    .disabled(command.is_disabled())
                    .when(command.is_disabled(), |button| button.opacity(0.38))
                    .accessibility_label(label.clone());
                if let Some(icon) = icon.clone() {
                    button = button.icon(icon.with_size(Size::Medium));
                }
                if !icon_only {
                    button = button.label(label.clone());
                } else {
                    button = button.tooltip(label.clone());
                }
                let (title, commands) = (title.clone(), commands.clone());
                let button = button.on_click(move |event, window, cx| {
                    Menu::open_at(
                        title.clone(),
                        commands.clone(),
                        event.position(),
                        window,
                        cx,
                    );
                });
                segment(button, icon_only)
            }
            Segment::Split {
                command,
                title,
                commands,
            } => {
                let icon = command.icon_ref().cloned();
                let icon_only = !roomy && icon.is_some();
                let (title, commands) = (title.clone(), commands.clone());
                let open = {
                    let (title, commands) = (title.clone(), commands.clone());
                    move |event: &gpui_kit::ClickEvent, window: &mut Window, cx: &mut App| {
                        Menu::open_at(
                            title.clone(),
                            commands.clone(),
                            event.position(),
                            window,
                            cx,
                        );
                    }
                };
                // The design kit's split button: one tonal pill, the leading
                // command, a 1 by 20 dp divider at 30% of the label colour,
                // and the caret's square. The leading half runs its own
                // command; the caret alone opens the menu, which stays live
                // even when the command is disabled.
                let leading = command
                    .segment(cx, icon_only)
                    .bg(gpui_kit::transparent_black())
                    .rounded_tl(pill)
                    .rounded_bl(pill)
                    .rounded_tr(Pixels::ZERO)
                    .rounded_br(Pixels::ZERO)
                    .h(height);
                let leading = if icon_only {
                    leading.w(height).px_0()
                } else {
                    leading.px(scale.space_l)
                };
                let caret =
                    crate::kit::tonal_button(ElementId::from((command.id().clone(), "caret")), cx)
                        .icon(Icon::new(IconName::ChevronDown).with_size(Size::Medium))
                        .accessibility_label("More options")
                        .tooltip("More options")
                        .bg(gpui_kit::transparent_black())
                        .rounded_tr(pill)
                        .rounded_br(pill)
                        .rounded_tl(Pixels::ZERO)
                        .rounded_bl(Pixels::ZERO)
                        .on_click(move |event, window, cx| open(event, window, cx))
                        .h(height)
                        .w(height)
                        .px_0();
                h_flex()
                    .flex_none()
                    .h(height)
                    .items_center()
                    .rounded_full()
                    .bg(palette.secondary_container)
                    .text_color(palette.on_secondary_container)
                    .child(leading)
                    .child(
                        div()
                            .flex_none()
                            .w(rems(0.0625))
                            .h(rems(1.25))
                            .bg(palette.on_secondary_container.opacity(0.3)),
                    )
                    .child(caret)
                    .into_any_element()
            }
        });

        h_flex()
            .id(self.id)
            .flex_none()
            .items_center()
            .gap(scale.group_gap)
            .children(segments)
            .into_any_element()
    }
}
