//! The colours an application paints its own parts with, by role.
//!
//! Both skins are Material 3, so there is one mapping from a role to a
//! colour: the roles come from [`crate::Palette`], which is the scheme's while
//! a scheme is worn and the nearest a Zed theme has while one is. What differs
//! between a desktop and a phone is the density ([`crate::Scale`]) and what a
//! pointer can do, never the colour a role names.
//!
//! A part an application makes of its own (an agent's step, a board) asks for
//! a role instead of a colour, and gets the same role in either skin: `raised`
//! is Material's surface container, the fill of a card, and `sunken` the
//! container a panel is drawn in.

use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Hsla, SharedString};

use crate::banner::Tone;
use crate::palette::ActivePalette;

/// The roles, resolved for the skin in use.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Colors {
    /// Running text.
    pub text: Hsla,
    /// Secondary text: details, metadata, what is quiet.
    pub muted: Hsla,
    /// The page.
    pub surface: Hsla,
    /// A card on the page: Material's surface container.
    pub raised: Hsla,
    /// A panel in the page, and a well for text a machine wrote.
    pub sunken: Hsla,
    /// The outline of what is outlined: a card's, a field's, a divider's.
    pub border: Hsla,
    /// The application's colour: a progress, the thing that is on.
    pub accent: Hsla,
    pub on_accent: Hsla,
    /// Under a pointer that is over something pressable: the content colour
    /// at 8 %.
    pub hover: Hsla,
    /// Under something being pressed: the content colour at 12 %.
    pub pressed: Hsla,
    /// The person's own message.
    pub mine: Hsla,
    pub on_mine: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
    pub info: Hsla,
    /// Text on the danger colour.
    pub on_danger: Hsla,
    /// A link in running text.
    pub link: Hsla,
    /// The ring around what has the keyboard's focus: Material's primary.
    pub focus: Hsla,
    /// The application's navigation (a sidebar, a rail): its fill, its
    /// text, the place that is open, and its edge.
    pub nav: Hsla,
    pub on_nav: Hsla,
    pub nav_selected: Hsla,
    pub nav_border: Hsla,
    /// The series of a chart, in order: the first is what a chart of one
    /// series is drawn in.
    pub chart: [Hsla; 5],
    /// Whether the colours are a dark scheme.
    pub dark: bool,
    /// The font for text a machine wrote.
    pub mono_font: SharedString,
}

impl Colors {
    pub fn global(cx: &App) -> Colors {
        let theme = cx.theme();
        let palette = cx.palette();
        let (success, warning, info) = (theme.success, theme.warning, theme.info);
        let chart = [
            theme.chart_1,
            theme.chart_2,
            theme.chart_3,
            theme.chart_4,
            theme.chart_5,
        ];
        Colors {
            text: palette.on_surface,
            muted: palette.on_surface_variant,
            surface: palette.surface,
            raised: palette.surface_container,
            sunken: palette.surface_low,
            border: palette.outline_variant,
            accent: palette.primary,
            on_accent: palette.on_primary,
            hover: palette.hover,
            pressed: palette.pressed,
            mine: palette.primary_container,
            on_mine: palette.on_primary_container,
            success,
            warning,
            danger: palette.error,
            info,
            on_danger: palette.on_error,
            link: theme.link,
            focus: palette.primary,
            nav: palette.surface_low,
            on_nav: palette.on_surface,
            nav_selected: palette.secondary_container,
            nav_border: palette.outline_variant,
            chart,
            dark: theme.mode.is_dark(),
            mono_font: theme.mono_font_family.clone(),
        }
    }

    /// The colour of a tone.
    pub fn tone(&self, tone: Tone) -> Hsla {
        match tone {
            Tone::Info => self.info,
            Tone::Success => self.success,
            Tone::Warning => self.warning,
            Tone::Danger => self.danger,
        }
    }
}

/// Reads the colours by role, the way `cx.theme()` reads the theme.
pub trait ActiveColors {
    fn colors(&self) -> Colors;
}

impl ActiveColors for App {
    fn colors(&self) -> Colors {
        Colors::global(self)
    }
}
