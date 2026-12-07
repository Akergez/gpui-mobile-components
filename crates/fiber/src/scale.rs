//! The lengths and durations of a skin: how tall a control is, how round a
//! sheet is, and how long a page takes to come in.
//!
//! Both skins are Material 3; what differs is the density the input asks
//! for. The **pointer** scale is Material at desktop density: controls of
//! 32, 36 and 40 px, rows of 44 and 56 px, an app bar of 52 px, a title bar
//! of 44 px and a status bar of 28 px. The **touch** scale is Material at
//! phone density: 40 dp buttons, 48 dp targets, 56 and 72 dp rows.
//!
//! Every length is in rems, so that both skins follow the theme's base font,
//! which is the application's zoom (Coding Guides, "Base font is the
//! application zoom control"). gpui-kit's theme cannot store a scale of the
//! application's own (`apply_semantic_tokens` keeps no custom spacing), so
//! the scale is a global of this crate, set by [`crate::init`] and
//! [`crate::set_input_mode`].
//!
//! Corners come from the Material shape scale and are the same in both
//! skins: 4 dp for fields, menus, snackbars and tooltips, 8 dp for chips and
//! table rows, 12 dp for cards and list rows, 16 dp for a FAB, 28 dp for
//! dialogs and sheets. What is a pill (a button, a segment, a switch, the
//! indicator of a destination) is drawn with `rounded_full()`, not with a
//! length from here.

use std::time::Duration;

use gpui_kit::{App, Global, Rems, rems};

use crate::env::InputMode;

/// The scale of the skin in use.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Scale {
    /// A button's height.
    pub control: Rems,
    /// A dense button's height: a toolbar's, a table header's.
    pub control_small: Rems,
    /// A prominent button's height.
    pub control_large: Rems,
    /// The least a pressable thing is in both directions.
    pub target: Rems,
    /// A one-line row of a list.
    pub row: Rems,
    /// A row with a title and a line under it.
    pub row_two_line: Rems,
    /// The bar across the top of a page.
    pub bar: Rems,
    /// A tab bar's height.
    pub tab: Rems,
    /// The room between the buttons of a button group (Material: 12 dp).
    pub group_gap: Rems,
    /// A text field's height: Material's 56 dp under a finger, 44 px on a
    /// desktop.
    pub field: Rems,
    /// The window's title bar, on a desktop.
    pub title_bar: Rems,
    /// The window's status bar, on a desktop.
    pub status_bar: Rems,
    /// The navigation bar along the bottom, without the system's inset.
    pub navigation_bar: Rems,
    /// The rail down the side.
    pub rail: Rems,
    /// The sidebar with labels.
    pub sidebar: Rems,
    /// The floating action button.
    pub fab: Rems,
    /// The small floating action button, stacked over the FAB.
    pub fab_small: Rems,
    /// Corners of fields, menus, snackbars, tooltips and code.
    pub radius_field: Rems,
    /// Corners of chips, table rows and skeletons.
    pub radius_chip: Rems,
    /// Corners of cards, list rows and panels.
    pub radius_container: Rems,
    /// Corners of a FAB and of an icon tile.
    pub radius_fab: Rems,
    /// Corners of sheets and dialogs.
    pub radius_sheet: Rems,
    /// The page title's size (Material's title-large).
    pub title: Rems,
    /// The root page's title, when it differs (headline-small).
    pub title_root: Rems,
    /// Running text.
    pub body: Rems,
    /// Secondary text: subtitles, metadata.
    pub small: Rems,
    /// A button's, a chip's and a table header's text (label-large).
    pub label: Rems,
    /// Room between things, from the least (an icon and its label) to the
    /// most (the parts of a page).
    pub space_xs: Rems,
    pub space_s: Rems,
    pub space_m: Rems,
    pub space_l: Rems,
    pub space_xl: Rems,
    /// A page coming in or going.
    pub page: Duration,
    /// A sheet coming up, going down, settling where a drag let it go.
    pub sheet_open: Duration,
    pub sheet_close: Duration,
    pub settle: Duration,
    /// How long a notice stays before it goes by itself.
    pub notice: Duration,
}

impl Scale {
    /// Material at desktop density: 36 px controls, 44 px rows, a 52 px app
    /// bar, a title bar and a status bar of the window's own.
    pub fn pointer() -> Self {
        Scale {
            control: rems(2.25),
            control_small: rems(2.),
            control_large: rems(2.5),
            target: rems(2.),
            row: rems(2.75),
            row_two_line: rems(3.5),
            bar: rems(3.25),
            tab: rems(3.),
            group_gap: rems(0.75),
            field: rems(2.75),
            title_bar: rems(2.75),
            status_bar: rems(1.75),
            navigation_bar: rems(5.),
            rail: rems(5.),
            sidebar: rems(20.),
            fab: rems(3.5),
            fab_small: rems(2.5),
            radius_field: rems(0.25),
            radius_chip: rems(0.5),
            radius_container: rems(0.75),
            radius_fab: rems(1.),
            radius_sheet: rems(1.75),
            title: rems(1.125),
            title_root: rems(1.5),
            body: rems(0.875),
            small: rems(0.75),
            label: rems(0.875),
            space_xs: rems(0.25),
            space_s: rems(0.5),
            space_m: rems(0.75),
            space_l: rems(1.),
            space_xl: rems(1.5),
            page: Duration::from_millis(250),
            sheet_open: Duration::from_millis(300),
            sheet_close: Duration::from_millis(200),
            settle: Duration::from_millis(200),
            notice: Duration::from_secs(6),
        }
    }

    /// Material at phone density: 40 dp buttons, 48 dp targets, 56 dp rows
    /// and fields, a navigation bar of 80 dp.
    pub fn touch() -> Self {
        Scale {
            control: rems(2.5),
            control_small: rems(2.5),
            control_large: rems(2.5),
            target: rems(3.),
            row: rems(3.5),
            row_two_line: rems(4.5),
            bar: rems(4.),
            tab: rems(3.),
            group_gap: rems(0.75),
            field: rems(3.5),
            title_bar: rems(0.),
            status_bar: rems(0.),
            navigation_bar: rems(5.),
            rail: rems(5.),
            sidebar: rems(17.5),
            fab: rems(3.5),
            fab_small: rems(2.5),
            radius_field: rems(0.25),
            radius_chip: rems(0.5),
            radius_container: rems(0.75),
            radius_fab: rems(1.),
            radius_sheet: rems(1.75),
            title: rems(1.375),
            title_root: rems(1.5),
            body: rems(1.),
            small: rems(0.875),
            label: rems(0.875),
            space_xs: rems(0.25),
            space_s: rems(0.5),
            space_m: rems(1.),
            space_l: rems(1.5),
            space_xl: rems(2.),
            page: Duration::from_millis(300),
            sheet_open: Duration::from_millis(300),
            sheet_close: Duration::from_millis(200),
            settle: Duration::from_millis(200),
            notice: Duration::from_secs(4),
        }
    }

    /// The scale for `input`.
    pub fn for_input(input: InputMode) -> Self {
        match input {
            InputMode::Pointer => Self::pointer(),
            InputMode::Touch => Self::touch(),
        }
    }

    pub(crate) fn install(input: InputMode, cx: &mut App) {
        cx.set_global(Self::for_input(input));
    }

    /// The scale in use; the pointer's before [`crate::init`].
    pub fn global(cx: &App) -> Scale {
        cx.try_global::<Scale>()
            .cloned()
            .unwrap_or_else(Scale::pointer)
    }
}

impl Global for Scale {}

/// Reads the scale in use, the way `cx.theme()` reads the theme.
pub trait ActiveScale {
    fn scale(&self) -> Scale;
}

impl ActiveScale for App {
    fn scale(&self) -> Scale {
        Scale::global(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_touch_target_is_at_least_48_dp_and_larger_than_a_pointers() {
        let (touch, pointer) = (Scale::touch(), Scale::pointer());
        assert!(touch.target.0 * 16. >= 48.);
        assert!(touch.target.0 > pointer.target.0);
        assert!(touch.row.0 > pointer.row.0);
    }

    #[test]
    fn a_pointer_control_is_at_least_32_px_and_never_larger_than_a_fingers() {
        let (touch, pointer) = (Scale::touch(), Scale::pointer());
        for control in [
            pointer.control_small,
            pointer.control,
            pointer.control_large,
        ] {
            assert!(
                control.0 * 16. >= 32.,
                "a pointer control is at least 32 px"
            );
            assert!(
                control.0 <= touch.control.0,
                "a pointer control is never larger than a finger's"
            );
        }
    }

    #[test]
    fn both_skins_share_the_material_shape_scale() {
        let (touch, pointer) = (Scale::touch(), Scale::pointer());
        for (touch_radius, pointer_radius) in [
            (touch.radius_field, pointer.radius_field),
            (touch.radius_chip, pointer.radius_chip),
            (touch.radius_container, pointer.radius_container),
            (touch.radius_fab, pointer.radius_fab),
            (touch.radius_sheet, pointer.radius_sheet),
        ] {
            assert_eq!(touch_radius, pointer_radius);
        }
        // Material's own steps: 4, 8, 12, 16 and 28 dp.
        let px = |rems: Rems| (rems.0 * 16.).round() as i32;
        assert_eq!([px(pointer.radius_field), px(pointer.radius_chip)], [4, 8]);
        assert_eq!(
            [px(pointer.radius_container), px(pointer.radius_fab)],
            [12, 16]
        );
        assert_eq!(px(pointer.radius_sheet), 28);
    }

    #[test]
    fn a_finger_has_a_56_dp_field_and_a_pointer_a_44_px_one() {
        let (touch, pointer) = (Scale::touch(), Scale::pointer());
        assert_eq!(touch.field.0 * 16., 56.);
        assert_eq!(pointer.field.0 * 16., 44.);
    }

    #[test]
    fn a_desktop_has_a_title_bar_and_a_status_bar_and_a_phone_has_neither() {
        let (touch, pointer) = (Scale::touch(), Scale::pointer());
        assert!(pointer.title_bar.0 > 0. && pointer.status_bar.0 > 0.);
        assert_eq!((touch.title_bar.0, touch.status_bar.0), (0., 0.));
    }
}
