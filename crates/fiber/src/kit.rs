//! Material's shape of gpui-kit's components: the one place where a button, a
//! dialog or a field of the toolkit is given the corners, the heights and the
//! colours Material gives it.
//!
//! Every intent draws through here. A control that is built elsewhere — a
//! button in a form, an action in a dialog — is one call away from being half
//! Material and half the toolkit's, which is what this module exists to make
//! impossible.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::IconName;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_kit::component::dialog::{Dialog, DialogClose};
use gpui_kit::component::popover::Popover;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Icon, Sizable, Size, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyView, App, Bounds, ElementId, FontWeight, Pixels, SharedString, Window, canvas, div, rems,
};

use crate::env::{Env, InputMode};
use crate::palette::ActivePalette;
use crate::scale::ActiveScale;

/// A Material button: a pill at the skin's control height, `space_l` of room
/// at each side, label-large text. Which button it is (`.primary()`,
/// `.danger()`, `.outline()`, `.ghost()`) is the caller's; what it measures
/// is not.
pub(crate) fn button(id: impl Into<ElementId>, cx: &App) -> Button {
    let scale = cx.scale();
    Button::new(id)
        .small()
        .rounded(cx.theme().radius_full())
        .h(scale.control)
        .px(scale.space_l)
        .text_size(scale.label)
        .font_weight(FontWeight::MEDIUM)
}

/// A Material icon button: a round target of the skin's size, its icon at the
/// size the input reads — 16 px under a pointer, 24 dp under a finger. It is
/// a ghost until a caller fills it (`.primary()`) or outlines it
/// (`.outline()`).
pub(crate) fn icon_button(id: impl Into<ElementId>, icon: Icon, env: Env, cx: &App) -> Button {
    let scale = cx.scale();
    let icon = match env.input() {
        InputMode::Pointer => icon.with_size(Size::Medium),
        InputMode::Touch => icon.with_size(Size::Large),
    };
    Button::new(id)
        .ghost()
        .small()
        .icon(icon)
        .rounded(cx.theme().radius_full())
        .size(scale.target)
}

/// A segment of a Material standard button group: the tonal container and
/// its label colour, with the state layers Material draws on it. The caller
/// gives it its height and, when it is an icon alone, its width.
pub(crate) fn tonal_button(id: impl Into<ElementId>, cx: &App) -> Button {
    let palette = cx.palette();
    let custom = ButtonCustomVariant::new(cx)
        .color(palette.secondary_container)
        .foreground(palette.on_secondary_container)
        .hover(
            palette
                .secondary_container
                .blend(palette.on_secondary_container.opacity(0.08)),
        )
        .active(
            palette
                .secondary_container
                .blend(palette.on_secondary_container.opacity(0.12)),
        );
    // The toolkit's custom variant paints its colour at a fifth of its alpha
    // (`mix_oklab(transparent, 0.2)`); an instance background is what makes a
    // segment a solid tonal container, with the hover layer still over it.
    button(id, cx)
        .custom(custom)
        .bg(palette.secondary_container)
        .text_color(palette.on_secondary_container)
}

/// A dialog's confirming action: a filled button — the primary colour, or
/// the error colour for what destroys. A dialog's commitment is a button with
/// a shape, not a line of coloured text.
pub(crate) fn dialog_primary(id: impl Into<ElementId>, destructive: bool, cx: &App) -> Button {
    let button = button(id, cx);
    if destructive {
        button.danger()
    } else {
        button.primary()
    }
}

/// A dialog's dismissing action: an outlined button.
pub(crate) fn dialog_secondary(id: impl Into<ElementId>, cx: &App) -> Button {
    button(id, cx).outline()
}

/// How wide a dialog is, in rems, when its owner says nothing. Material's
/// dialog is at most 560 dp wide; on a desktop that is a column too narrow to
/// hold a form's labels beside their fields, so the system's own dialog is
/// wider — a third more — and it stays inside the window's margins, which the
/// toolkit enforces.
const DIALOG_WIDTH: f32 = 36.;

/// The room a dialog has around what it holds, in rems: the toolkit's `p_6`,
/// which is what the surface is padded with.
const DIALOG_ROOM: f32 = 1.5;

/// The room the toolkit keeps between a dialog and the window's edges, in
/// rems. What a dialog holds is kept inside it, so that the dialog is never
/// taller than the toolkit will draw.
const DIALOG_MARGIN: f32 = 1.5;

/// gpui-kit's dialog, as the design draws it, with `content` in the middle of
/// the window.
///
/// The surface, the corners, the width and the room are Material's, in rems,
/// so that they follow the interface's size; the close button, the scrim, the
/// keys and the layers are the toolkit's own. The toolkit anchors a dialog a
/// tenth of the way down the window, and Material's stands in the middle —
/// how tall it is is not known until it has been laid out, so what it holds is
/// measured as it is drawn and the dialog is put in the middle from the next
/// frame on. Until it has been measured it is not shown, so that it is never
/// seen in one place and then moved.
///
/// `content` is the whole of what the dialog holds: its title, its body and
/// its actions, one under another. The toolkit's own title and footer slots are
/// not used: they are laid out around what a dialog holds, and the middle of
/// the window is a matter of how tall all of it is together.
pub(crate) fn dialog(
    id: impl Into<ElementId>,
    dialog: Dialog,
    content: impl IntoElement,
    window: &mut Window,
    cx: &mut App,
) -> Dialog {
    let (palette, scale) = (cx.palette(), cx.scale());
    let id = id.into();
    let height = window
        .use_keyed_state(
            (
                ElementId::from("fiber-dialog-height"),
                SharedString::from(id.to_string()),
            ),
            cx,
            |_, _| Rc::new(Cell::new(Pixels::ZERO)),
        )
        .read(cx)
        .clone();
    let measured = height.get();
    let room = window.viewport_size().height;
    let margin_top = match measured > Pixels::ZERO {
        true => ((room - measured - window.rem_size() * DIALOG_ROOM * 2.) / 2.).max(Pixels::ZERO),
        false => room / 10.,
    };
    dialog
        .w(rems(DIALOG_WIDTH).to_pixels(cx.theme().font_size))
        .bg(palette.dialog)
        .border_0()
        .rounded(scale.radius_sheet)
        .p_6()
        .margin_top(margin_top)
        .when(measured == Pixels::ZERO, |dialog| dialog.opacity(0.))
        // The title row owns the close action. The toolkit's default close
        // control is anchored to the surface edge, which leaves it above the
        // heading when the dialog uses its own title layout.
        .close_button(false)
        .child(
            div().relative().child(content).child(
                canvas(
                    move |bounds: Bounds<Pixels>, window, cx| {
                        if height.get() != bounds.size.height {
                            height.set(bounds.size.height);
                            // Outside the frame this is drawn in, or the
                            // window would not be marked as needing one.
                            window.defer(cx, |window, _| window.refresh());
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            ),
        )
}

/// What a dialog holds, one thing under another with the skin's room between
/// them: its title, its body, its actions. It is never taller than the window
/// has room for — the room the toolkit leaves around a dialog, and its own
/// padding — and a body that would make it so scrolls inside it, which is
/// what [`crate::Form`] does with its fields.
pub(crate) fn dialog_content(window: &Window) -> gpui_kit::Div {
    gpui_kit::component::v_flex()
        .max_h(dialog_content_height(window))
        .gap_4()
}

/// The most a dialog's content may be tall: the window less the room the
/// toolkit keeps around the surface and the surface's own padding.
pub(crate) fn dialog_content_height(window: &Window) -> Pixels {
    window.viewport_size().height - window.rem_size() * (DIALOG_ROOM * 2. + DIALOG_MARGIN * 2.)
}

/// The body of a dialog: what takes the room the dialog has left when it is
/// taller than the window, and what scrolls inside it — which is the body's
/// own doing, as a form's fields scroll inside theirs.
pub(crate) fn dialog_body_area(body: impl IntoElement) -> gpui_kit::Div {
    div().flex_grow(1.).flex_shrink(1.).min_h_0().child(body)
}

/// A dialog's title, as the design draws it: headline-small, at rest, in the
/// text colour, with the close control in the title's row.
pub(crate) fn dialog_title(text: impl Into<SharedString>, cx: &App) -> gpui_kit::Div {
    let (palette, scale) = (cx.palette(), cx.scale());
    h_flex()
        .flex_none()
        .w_full()
        .text_size(scale.title_root)
        .font_weight(FontWeight::NORMAL)
        .text_color(palette.on_surface)
        .child(text.into())
        .child(div().ml_auto().child(dialog_close(cx)))
}

/// The close control of a dialog: a round ghost button of `control_large`,
/// the 24 dp Material icon centred in it and in the title's line.
fn dialog_close(cx: &App) -> impl IntoElement {
    let (palette, scale) = (cx.palette(), cx.scale());
    DialogClose::new().child(
        Button::new("dialog-close")
            .large()
            .ghost()
            .icon(IconName::Close)
            .size(scale.control_large)
            .rounded(cx.theme().radius_full())
            .text_color(palette.on_surface_variant)
            .accessibility_label("Close"),
    )
}

/// What a dialog says under its title: body-medium, in the secondary colour.
pub(crate) fn dialog_body(text: impl Into<SharedString>, cx: &App) -> gpui_kit::Div {
    let (palette, scale) = (cx.palette(), cx.scale());
    div()
        .text_size(scale.body)
        .text_color(palette.on_surface_variant)
        .child(text.into())
}

/// A dialog's actions: at its end, 8 dp apart. The buttons are the caller's
/// own — gpui-kit's `DialogAction` and `DialogClose` wrappers fill the width
/// of what holds them, which spreads a dialog's actions across its whole
/// width.
pub(crate) fn dialog_actions() -> gpui_kit::Div {
    h_flex().flex_none().w_full().justify_end().gap_2()
}

/// Closes the dialog in front, as an action in it does.
pub(crate) fn close_dialog(window: &mut Window, cx: &mut App) {
    gpui_kit::component::WindowExt::close_dialog(window, cx);
}

/// Material's tooltip: the inverse surface, 4 dp corners, no outline, the
/// text in the inverse colour. A gpui-kit `Button` keeps the toolkit's own
/// tooltip — it is the one that shows an action's key binding, and the trait
/// that would let another one be given is private to the toolkit.
pub(crate) fn tooltip(text: impl Into<SharedString>, window: &mut Window, cx: &mut App) -> AnyView {
    let (palette, scale) = (cx.palette(), cx.scale());
    Tooltip::new(text.into())
        .bg(palette.inverse_surface)
        .text_color(palette.inverse_on_surface)
        .border_color(gpui_kit::transparent_black())
        .rounded(scale.radius_field)
        .build(window, cx)
}

/// Material's popover surface: the container colour, 4 dp corners. What it
/// holds is the caller's; the frame is not the toolkit's.
pub(crate) fn popover(popover: Popover, cx: &App) -> Popover {
    let (palette, scale) = (cx.palette(), cx.scale());
    popover
        .bg(palette.surface_container)
        .text_color(palette.on_surface)
        .rounded(scale.radius_field)
}

/// Material's menu width. The toolkit's own items are denser than Material's
/// and their height is not a setting; what can be given is the room around
/// them, so that a menu is not a narrow column of rows. In rems, so that it
/// follows the interface's size.
pub(crate) fn menu_width(cx: &App) -> gpui_kit::Pixels {
    rems(15.).to_pixels(cx.theme().font_size)
}

/// The toned surface of the menus and popovers this crate does not draw
/// itself — its corner is put on where those are drawn, so that a tooltip's
/// small corner is not changed with it — and Material's scrim behind a
/// dialog. The toolkit's dialog reads the theme's overlay, which is a
/// twentieth of the way to black where Material's is a third. So the theme is
/// put right once, and put right again whenever a theme is changed under it.
pub(crate) fn install_theme(cx: &mut App) {
    use gpui_kit::component::Theme;
    let put_right = |cx: &mut App| {
        let radius = cx.theme().font_size * 0.25;
        let scrim = cx.palette().scrim;
        let popover = cx.palette().surface_container;
        // `global_mut` notifies the theme's observers: touching it when
        // nothing changed would call this function again forever. Set the
        // colour only when it differs, and refresh the windows ourselves —
        // `Theme::update` below would reconcile the token with it and repaint
        // every Button tooltip.
        if cx.theme().popover != popover {
            Theme::global_mut(cx).popover = popover;
            cx.refresh_windows();
        }
        if cx.theme().radius != radius || cx.theme().overlay != scrim {
            Theme::update(cx, |theme| {
                theme.radius = radius;
                theme.overlay = scrim;
            });
        }
    };
    put_right(cx);
    cx.observe_global::<Theme>(move |cx| put_right(cx)).detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui_kit::test]
    fn the_menu_surface_does_not_repaint_tooltips(cx: &mut gpui_kit::TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            let tooltip_before = cx.theme().tokens.popover;
            crate::init(crate::env::InputMode::Pointer, cx);
            assert_eq!(
                cx.theme().tokens.popover,
                tooltip_before,
                "a tooltip keeps the surface its theme gave it"
            );
            assert_eq!(cx.theme().popover, cx.palette().surface_container);
        });
    }
}
