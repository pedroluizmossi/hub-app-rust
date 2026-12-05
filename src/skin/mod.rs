//! Window skins: backdrop, frame, header, fonts and colors of the interface.
//!
//! A skin is just a table of values; the screen (`ui/hub.slint`) reads everything from the
//! `Skin` global. The built-in ones are in `BUILTIN`; the user's come from `skins/<key>.toml`
//! (see `user.rs`). The panel backdrop is one of the backdrops of `backdrop.rs`, by name. The
//! apps' content follows each app's theme; with the "auto" theme, the app uses the skin's `app_theme`.
//!
//! On top of the skin, the config can change the accent color (`effective`) and the text
//! size (`apply`).

pub mod backdrop;
pub mod color;
pub mod user;

use std::sync::RwLock;

use slint::{Color, ComponentHandle};

use crate::ui::{HubWindow, Skin as SkinGlobal};
use color::mix;

/// Style of the header buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Buttons {
    /// Line icon with a thin border.
    Icon,
    /// Text in brackets: `[ pin ]`.
    Bracket,
    /// Light block with a hard shadow and a pixel icon.
    Chunky,
}

/// How the app name shows in the title.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleStyle {
    /// `MINIUTILS`
    Upper,
    /// `MiniUtils`
    Plain,
    /// `miniutils@tray:~$`
    Prompt,
}

impl TitleStyle {
    pub fn format(self, name: &str) -> String {
        match self {
            TitleStyle::Upper => name.to_uppercase(),
            TitleStyle::Plain => name.to_string(),
            TitleStyle::Prompt => format!("{}@{}:~$", name.to_lowercase().split_whitespace().collect::<Vec<_>>().join("-"), crate::tr!("tray")),
        }
    }
}

/// What shows next to the title.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    /// `// 2 APPS · 3 × 2`
    Grid,
    /// `good evening · 21:57`
    Greeting,
    None,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Skin {
    pub key: &'static str,
    /// Display name in English (`tr_noop!`), shown through [`Skin::name`]. A skin read from a
    /// file carries the user's own name here.
    pub label: &'static str,
    /// Theme of the apps that chose "Follows the window".
    pub app_theme: &'static str,
    /// Panel backdrop: key of a backdrop from `backdrop` (built-in or from a file).
    pub backdrop: &'static str,

    // surfaces (0xRRGGBB)
    pub bg: u32,
    pub panel: u32,
    pub panel_top: Option<u32>,
    pub edge: u32,
    pub edge_inner: Option<u32>,
    pub line: u32,
    pub surface: u32,
    pub surface_edge: u32,
    pub field: u32,
    pub field_edge: u32,
    pub slot: u32,
    // text
    pub ink: u32,
    pub sub: u32,
    pub dim: u32,
    pub panel_ink: u32,
    pub panel_sub: u32,
    pub tag_ink: u32,
    // accents
    pub accent: u32,
    pub accent_ink: u32,
    pub accent2: u32,
    pub hover: u32,
    pub danger: u32,
    pub bad: u32,

    // shape (logical pixels)
    pub chamfer: f32,
    pub border: f32,
    pub header_h: f32,
    pub header_line: f32,
    pub panel_top_h: f32,
    pub footer_h: f32,
    pub card_alpha: f32,

    // fonts
    pub font_ui: &'static str,
    pub font_mono: &'static str,
    pub font_title: &'static str,

    // header
    pub title: TitleStyle,
    pub title_size: f32,
    pub title_weight: i32,
    pub title_spacing: f32,
    pub title_cursor: bool,
    /// Pixel icon (8×8 frame) and its cut-out.
    pub title_icon: &'static str,
    pub title_icon_cut: &'static str,
    pub tag: Tag,
    pub buttons: Buttons,
}

const CHAKRA: &str = "Chakra Petch";
const MONO: &str = "JetBrains Mono";
const PIXEL: &str = "Pixelify Sans";

pub static BUILTIN: &[Skin] = &[
    Skin {
        key: "neon",
        label: "Neon",
        app_theme: "neon",
        backdrop: "neon",
        bg: 0x0B0912, panel: 0x0B0912, panel_top: None, edge: 0x2E2546, edge_inner: None, line: 0x1E1830,
        surface: 0x120A1F, surface_edge: 0x3A1F55, field: 0x0D0717, field_edge: 0x3A2A55, slot: 0x2A4A55,
        ink: 0xEDE6FF, sub: 0xC9BEE6, dim: 0x8E80AA, panel_ink: 0xEDE6FF, panel_sub: 0xC9BEE6, tag_ink: 0x8E80AA,
        accent: 0x3DF2FF, accent_ink: 0x04161A, accent2: 0xFF3DB8, hover: 0x24123A, danger: 0xFF8095, bad: 0xFF4D6A,
        chamfer: 18.0, border: 1.0, header_h: 48.0, header_line: 1.0, panel_top_h: 0.0, footer_h: 0.0, card_alpha: 1.0,
        font_ui: CHAKRA, font_mono: MONO, font_title: CHAKRA,
        title: TitleStyle::Upper, title_size: 18.0, title_weight: 700, title_spacing: 3.2, title_cursor: false,
        title_icon: "", title_icon_cut: "", tag: Tag::Grid, buttons: Buttons::Icon,
    },
    Skin {
        key: "terminal",
        label: "Terminal",
        app_theme: "matrix",
        backdrop: "terminal",
        bg: 0x030A05, panel: 0x061209, panel_top: None, edge: 0x1F4D2A, edge_inner: None, line: 0x16391F,
        surface: 0x061209, surface_edge: 0x16391F, field: 0x030A05, field_edge: 0x1F4D2A, slot: 0x12301A,
        ink: 0xB9F5B0, sub: 0x8FD486, dim: 0x6FB866, panel_ink: 0xB9F5B0, panel_sub: 0x8FD486, tag_ink: 0x6FB866,
        accent: 0x7CFF6B, accent_ink: 0x031006, accent2: 0xE6FF5C, hover: 0x0E2A14, danger: 0xFF7A6B, bad: 0xFF5C4D,
        chamfer: 0.0, border: 1.0, header_h: 44.0, header_line: 1.0, panel_top_h: 0.0, footer_h: 28.0, card_alpha: 1.0,
        font_ui: MONO, font_mono: MONO, font_title: MONO,
        title: TitleStyle::Prompt, title_size: 14.0, title_weight: 400, title_spacing: 0.0, title_cursor: true,
        title_icon: "", title_icon_cut: "", tag: Tag::None, buttons: Buttons::Bracket,
    },
    Skin {
        key: "aconchego",
        label: crate::tr_noop!("Cozy"),
        app_theme: "aconchego",
        backdrop: "papel",
        bg: 0xF4E6CC, panel: 0x8A5F40, panel_top: Some(0xA87650), edge: 0x4A3122, edge_inner: Some(0x8A5F40), line: 0x4A3122,
        surface: 0xFBF1DE, surface_edge: 0xD9BF97, field: 0xFFF8EC, field_edge: 0xB8936A, slot: 0xB8936A,
        ink: 0x3E2A1E, sub: 0x6F5A4A, dim: 0x8A6E58, panel_ink: 0xFFF3DC, panel_sub: 0xF4E6CC, tag_ink: 0xF4E6CC,
        accent: 0xC0602F, accent_ink: 0xFFF3DC, accent2: 0x3F8A3A, hover: 0xEAD6B3, danger: 0xA8402A, bad: 0xB4322A,
        chamfer: 0.0, border: 6.0, header_h: 48.0, header_line: 4.0, panel_top_h: 3.0, footer_h: 10.0, card_alpha: 1.0,
        font_ui: PIXEL, font_mono: PIXEL, font_title: PIXEL,
        title: TitleStyle::Plain, title_size: 22.0, title_weight: 700, title_spacing: 0.0, title_cursor: false,
        title_icon: "M3 0h2v1H3zM2 1h4v1H2zM1 2h6v1H1zM0 3h8v1H0zM1 4h6v4H1z", title_icon_cut: "M3 5h2v3H3z",
        tag: Tag::None, buttons: Buttons::Chunky,
    },
    Skin {
        key: "noite",
        label: crate::tr_noop!("Rainy night"),
        app_theme: "noite",
        backdrop: "cidade",
        bg: 0x0C1024, panel: 0x0F1430, panel_top: None, edge: 0x2C3566, edge_inner: None, line: 0x252E5A,
        surface: 0x10163A, surface_edge: 0x2C3566, field: 0x0A0E22, field_edge: 0x2C3566, slot: 0x2C3566,
        ink: 0xE4E8FF, sub: 0xB9C2F0, dim: 0x7F89BF, panel_ink: 0xE4E8FF, panel_sub: 0xB9C2F0, tag_ink: 0xFFC46B,
        accent: 0xFFC46B, accent_ink: 0x1A1205, accent2: 0xFF6FB5, hover: 0x1A2250, danger: 0xFF8A9A, bad: 0xFF5C6C,
        chamfer: 0.0, border: 1.0, header_h: 48.0, header_line: 1.0, panel_top_h: 0.0, footer_h: 0.0, card_alpha: 0.84,
        font_ui: CHAKRA, font_mono: MONO, font_title: PIXEL,
        title: TitleStyle::Plain, title_size: 22.0, title_weight: 700, title_spacing: 0.0, title_cursor: false,
        title_icon: "", title_icon_cut: "", tag: Tag::Greeting, buttons: Buttons::Icon,
    },
    // the four below reuse the backdrops above, painted with each one's colors
    Skin {
        key: "synthwave",
        label: "Synthwave",
        app_theme: "synthwave",
        backdrop: "neon",
        bg: 0x0E0420, panel: 0x0E0420, panel_top: None, edge: 0x3B1A66, edge_inner: None, line: 0x24103F,
        surface: 0x170833, surface_edge: 0x4A1F7A, field: 0x0B031A, field_edge: 0x4A2A80, slot: 0x5A2A55,
        ink: 0xFFE8FF, sub: 0xD9B8F0, dim: 0xA787C8, panel_ink: 0xFFE8FF, panel_sub: 0xD9B8F0, tag_ink: 0xA787C8,
        accent: 0xFF8A00, accent_ink: 0x1A0800, accent2: 0xFF6EC7, hover: 0x2A0F4A, danger: 0xFF8095, bad: 0xFF4D6A,
        chamfer: 10.0, border: 1.0, header_h: 48.0, header_line: 1.0, panel_top_h: 0.0, footer_h: 0.0, card_alpha: 1.0,
        font_ui: CHAKRA, font_mono: MONO, font_title: CHAKRA,
        title: TitleStyle::Upper, title_size: 18.0, title_weight: 700, title_spacing: 3.2, title_cursor: false,
        title_icon: "", title_icon_cut: "", tag: Tag::Grid, buttons: Buttons::Icon,
    },
    Skin {
        key: "gelo",
        label: crate::tr_noop!("Ice"),
        app_theme: "ghost",
        backdrop: "terminal",
        bg: 0x020B14, panel: 0x041321, panel_top: None, edge: 0x1C3B55, edge_inner: None, line: 0x123049,
        surface: 0x061A2B, surface_edge: 0x163852, field: 0x020B14, field_edge: 0x1F4766, slot: 0x163852,
        ink: 0xE8F6FF, sub: 0xA9C9E0, dim: 0x82A9C6, panel_ink: 0xE8F6FF, panel_sub: 0xA9C9E0, tag_ink: 0x82A9C6,
        accent: 0x4FC3F7, accent_ink: 0x021627, accent2: 0x64FFDA, hover: 0x0B2740, danger: 0xFF8A80, bad: 0xFF5252,
        chamfer: 0.0, border: 1.0, header_h: 44.0, header_line: 1.0, panel_top_h: 0.0, footer_h: 28.0, card_alpha: 1.0,
        font_ui: MONO, font_mono: MONO, font_title: MONO,
        title: TitleStyle::Prompt, title_size: 14.0, title_weight: 400, title_spacing: 0.0, title_cursor: true,
        title_icon: "", title_icon_cut: "", tag: Tag::None, buttons: Buttons::Bracket,
    },
    Skin {
        key: "vaporwave",
        label: "Vaporwave",
        app_theme: "vaporwave",
        backdrop: "papel",
        bg: 0x1E1230, panel: 0x2B1B3D, panel_top: Some(0x3A2550), edge: 0x6E5A85, edge_inner: Some(0x2B1B3D), line: 0x6E5A85,
        surface: 0x2B1B3D, surface_edge: 0x4E3A66, field: 0x1E1230, field_edge: 0x6E5A85, slot: 0x4E3A66,
        ink: 0xFFF0FB, sub: 0xD9C2EC, dim: 0xB49BCB, panel_ink: 0xFFF0FB, panel_sub: 0xD9C2EC, tag_ink: 0xD9C2EC,
        accent: 0x7DF9FF, accent_ink: 0x1E1230, accent2: 0xFF9ECF, hover: 0x3A2550, danger: 0xFF8FB0, bad: 0xFF5C8A,
        chamfer: 0.0, border: 4.0, header_h: 48.0, header_line: 3.0, panel_top_h: 3.0, footer_h: 10.0, card_alpha: 1.0,
        font_ui: CHAKRA, font_mono: MONO, font_title: PIXEL,
        title: TitleStyle::Plain, title_size: 22.0, title_weight: 700, title_spacing: 0.0, title_cursor: false,
        title_icon: "", title_icon_cut: "", tag: Tag::None, buttons: Buttons::Chunky,
    },
    Skin {
        key: "akira",
        label: "Akira",
        app_theme: "akira",
        backdrop: "cidade",
        bg: 0x0D0303, panel: 0x140505, panel_top: None, edge: 0x4A1515, edge_inner: None, line: 0x2E0B0B,
        surface: 0x1A0606, surface_edge: 0x4A1515, field: 0x0D0303, field_edge: 0x5A1F1F, slot: 0x4A1515,
        ink: 0xFFECEC, sub: 0xE0B5B5, dim: 0xB58585, panel_ink: 0xFFECEC, panel_sub: 0xE0B5B5, tag_ink: 0xFF6A6A,
        accent: 0xFF3B3B, accent_ink: 0x120000, accent2: 0xF5F5F5, hover: 0x2A0A0A, danger: 0xFF8A8A, bad: 0xFF5C5C,
        chamfer: 0.0, border: 1.0, header_h: 48.0, header_line: 1.0, panel_top_h: 0.0, footer_h: 0.0, card_alpha: 0.84,
        font_ui: CHAKRA, font_mono: MONO, font_title: CHAKRA,
        title: TitleStyle::Upper, title_size: 18.0, title_weight: 700, title_spacing: 3.2, title_cursor: false,
        title_icon: "", title_icon_cut: "", tag: Tag::Greeting, buttons: Buttons::Icon,
    },
    // the seven below follow well-known editor palettes: flat, mono, the `glow` backdrop
    Skin {
        key: "gruvbox",
        label: "Gruvbox Dark",
        app_theme: "gruvbox",
        backdrop: "glow",
        bg: 0x282828, panel: 0x1D2021, panel_top: None, edge: 0x504945, edge_inner: None, line: 0x3C3836,
        surface: 0x32302F, surface_edge: 0x504945, field: 0x1D2021, field_edge: 0x504945, slot: 0x504945,
        ink: 0xEBDBB2, sub: 0xA89984, dim: 0xA59581, panel_ink: 0xEBDBB2, panel_sub: 0xA89984, tag_ink: 0xFABD2F,
        accent: 0xFE8019, accent_ink: 0x1D2021, accent2: 0xFABD2F, hover: 0x3C3836, danger: 0xFB4934, bad: 0xFB4934,
        chamfer: 0.0, border: 1.0, header_h: 48.0, header_line: 1.0, panel_top_h: 0.0, footer_h: 0.0, card_alpha: 0.92,
        font_ui: MONO, font_mono: MONO, font_title: PIXEL,
        title: TitleStyle::Plain, title_size: 22.0, title_weight: 700, title_spacing: 0.0, title_cursor: false,
        title_icon: "", title_icon_cut: "", tag: Tag::None, buttons: Buttons::Icon,
    },
    Skin {
        key: "catppuccin",
        label: "Catppuccin Mocha",
        app_theme: "catppuccin",
        backdrop: "glow",
        bg: 0x1E1E2E, panel: 0x11111B, panel_top: None, edge: 0x45475A, edge_inner: None, line: 0x313244,
        surface: 0x181825, surface_edge: 0x45475A, field: 0x11111B, field_edge: 0x45475A, slot: 0x45475A,
        ink: 0xCDD6F4, sub: 0xBAC2DE, dim: 0x81869E, panel_ink: 0xCDD6F4, panel_sub: 0xBAC2DE, tag_ink: 0xF5C2E7,
        accent: 0xCBA6F7, accent_ink: 0x11111B, accent2: 0xF5C2E7, hover: 0x313244, danger: 0xF38BA8, bad: 0xF38BA8,
        chamfer: 0.0, border: 1.0, header_h: 48.0, header_line: 1.0, panel_top_h: 0.0, footer_h: 0.0, card_alpha: 0.92,
        font_ui: MONO, font_mono: MONO, font_title: PIXEL,
        title: TitleStyle::Plain, title_size: 22.0, title_weight: 700, title_spacing: 0.0, title_cursor: false,
        title_icon: "", title_icon_cut: "", tag: Tag::None, buttons: Buttons::Icon,
    },
    Skin {
        key: "nord",
        label: "Nord",
        app_theme: "nord",
        backdrop: "glow",
        bg: 0x2E3440, panel: 0x242933, panel_top: None, edge: 0x434C5E, edge_inner: None, line: 0x3B4252,
        surface: 0x323845, surface_edge: 0x434C5E, field: 0x242933, field_edge: 0x434C5E, slot: 0x434C5E,
        ink: 0xECEFF4, sub: 0xD8DEE9, dim: 0x96A1B5, panel_ink: 0xECEFF4, panel_sub: 0xD8DEE9, tag_ink: 0x81A1C1,
        accent: 0x88C0D0, accent_ink: 0x242933, accent2: 0x81A1C1, hover: 0x3B4252, danger: 0xC16770, bad: 0xC16770,
        chamfer: 0.0, border: 1.0, header_h: 48.0, header_line: 1.0, panel_top_h: 0.0, footer_h: 0.0, card_alpha: 0.92,
        font_ui: MONO, font_mono: MONO, font_title: PIXEL,
        title: TitleStyle::Plain, title_size: 22.0, title_weight: 700, title_spacing: 0.0, title_cursor: false,
        title_icon: "", title_icon_cut: "", tag: Tag::None, buttons: Buttons::Icon,
    },
    Skin {
        key: "rose-pine",
        label: "Rosé Pine",
        app_theme: "rose-pine",
        backdrop: "glow",
        bg: 0x191724, panel: 0x12101A, panel_top: None, edge: 0x403D52, edge_inner: None, line: 0x26233A,
        surface: 0x1F1D2E, surface_edge: 0x403D52, field: 0x12101A, field_edge: 0x403D52, slot: 0x403D52,
        ink: 0xE0DEF4, sub: 0x908CAA, dim: 0x87849E, panel_ink: 0xE0DEF4, panel_sub: 0x908CAA, tag_ink: 0xC4A7E7,
        accent: 0xEBBCBA, accent_ink: 0x12101A, accent2: 0xC4A7E7, hover: 0x26233A, danger: 0xEB6F92, bad: 0xEB6F92,
        chamfer: 0.0, border: 1.0, header_h: 48.0, header_line: 1.0, panel_top_h: 0.0, footer_h: 0.0, card_alpha: 0.92,
        font_ui: MONO, font_mono: MONO, font_title: PIXEL,
        title: TitleStyle::Plain, title_size: 22.0, title_weight: 700, title_spacing: 0.0, title_cursor: false,
        title_icon: "", title_icon_cut: "", tag: Tag::None, buttons: Buttons::Icon,
    },
    Skin {
        key: "everforest",
        label: "Everforest Dark",
        app_theme: "everforest",
        backdrop: "glow",
        bg: 0x2D353B, panel: 0x232A2E, panel_top: None, edge: 0x475258, edge_inner: None, line: 0x3D484D,
        surface: 0x343F44, surface_edge: 0x475258, field: 0x232A2E, field_edge: 0x475258, slot: 0x475258,
        ink: 0xD3C6AA, sub: 0xA0AAA0, dim: 0xA7A998, panel_ink: 0xD3C6AA, panel_sub: 0x9DA9A0, tag_ink: 0x83C092,
        accent: 0xA7C080, accent_ink: 0x232A2E, accent2: 0x83C092, hover: 0x3D484D, danger: 0xE67E80, bad: 0xE67E80,
        chamfer: 0.0, border: 1.0, header_h: 48.0, header_line: 1.0, panel_top_h: 0.0, footer_h: 0.0, card_alpha: 0.92,
        font_ui: MONO, font_mono: MONO, font_title: PIXEL,
        title: TitleStyle::Plain, title_size: 22.0, title_weight: 700, title_spacing: 0.0, title_cursor: false,
        title_icon: "", title_icon_cut: "", tag: Tag::None, buttons: Buttons::Icon,
    },
    Skin {
        key: "kanagawa",
        label: "Kanagawa Wave",
        app_theme: "kanagawa",
        backdrop: "glow",
        bg: 0x1F1F28, panel: 0x16161D, panel_top: None, edge: 0x363646, edge_inner: None, line: 0x2A2A37,
        surface: 0x252530, surface_edge: 0x363646, field: 0x16161D, field_edge: 0x363646, slot: 0x363646,
        ink: 0xDCD7BA, sub: 0xC8C093, dim: 0x8F8D7F, panel_ink: 0xDCD7BA, panel_sub: 0xC8C093, tag_ink: 0xE6C384,
        accent: 0xFFA066, accent_ink: 0x16161D, accent2: 0xE6C384, hover: 0x2A2A37, danger: 0xFF5D62, bad: 0xFF5D62,
        chamfer: 0.0, border: 1.0, header_h: 48.0, header_line: 1.0, panel_top_h: 0.0, footer_h: 0.0, card_alpha: 0.92,
        font_ui: MONO, font_mono: MONO, font_title: PIXEL,
        title: TitleStyle::Plain, title_size: 22.0, title_weight: 700, title_spacing: 0.0, title_cursor: false,
        title_icon: "", title_icon_cut: "", tag: Tag::None, buttons: Buttons::Icon,
    },
    Skin {
        key: "tokyonight",
        label: "Tokyo Night",
        app_theme: "tokyonight",
        backdrop: "glow",
        bg: 0x1A1B26, panel: 0x16161E, panel_top: None, edge: 0x414868, edge_inner: None, line: 0x292E42,
        surface: 0x1F2335, surface_edge: 0x414868, field: 0x16161E, field_edge: 0x414868, slot: 0x414868,
        ink: 0xC0CAF5, sub: 0xA9B1D6, dim: 0x7F89B3, panel_ink: 0xC0CAF5, panel_sub: 0xA9B1D6, tag_ink: 0xBB9AF7,
        accent: 0x7AA2F7, accent_ink: 0x16161E, accent2: 0xBB9AF7, hover: 0x292E42, danger: 0xF7768E, bad: 0xF7768E,
        chamfer: 0.0, border: 1.0, header_h: 48.0, header_line: 1.0, panel_top_h: 0.0, footer_h: 0.0, card_alpha: 0.92,
        font_ui: MONO, font_mono: MONO, font_title: PIXEL,
        title: TitleStyle::Plain, title_size: 22.0, title_weight: 700, title_spacing: 0.0, title_cursor: false,
        title_icon: "", title_icon_cut: "", tag: Tag::None, buttons: Buttons::Icon,
    },
];

/// Fonts bundled in the binary (see `ui/hub.slint`): the only ones accepted in a file skin.
pub const FONTS: &[&str] = &[CHAKRA, MONO, PIXEL];

/// Skins read from files (after the built-in ones); leaked on each reload, like the themes.
static EXTRA: RwLock<Vec<&'static Skin>> = RwLock::new(Vec::new());

pub fn set_extra(list: Vec<Skin>) {
    let leaked = list.into_iter().map(|s| &*Box::leak(Box::new(s))).collect();
    if let Ok(mut extra) = EXTRA.write() {
        *extra = leaked;
    }
}

/// All skins: the built-in ones and then those from files.
pub fn all() -> Vec<&'static Skin> {
    let extra = EXTRA.read().map(|e| e.clone()).unwrap_or_default();
    BUILTIN.iter().chain(extra).collect()
}

pub fn find(key: &str) -> Option<&'static Skin> {
    if let Some(s) = BUILTIN.iter().find(|s| s.key == key) {
        return Some(s);
    }
    EXTRA.read().ok()?.iter().copied().find(|s| s.key == key)
}

/// The skin `key`, or the first one if it doesn't exist (a skin file that went away).
pub fn get(key: &str) -> &'static Skin {
    find(key).unwrap_or(&BUILTIN[0])
}

pub fn index_of(key: &str) -> usize {
    all().iter().position(|s| s.key == key).unwrap_or(0)
}

/// Accent colors the user can pick (Settings › Appearance): config key, label (`tr_noop!`)
/// and color. The color is adjusted to the skin to stay readable (`effective`).
pub const ACCENTS: &[(&str, &str, u32)] = &[
    ("ciano", crate::tr_noop!("Cyan"), 0x3DF2FF),
    ("magenta", "Magenta", 0xFF3DB8),
    ("ambar", crate::tr_noop!("Amber"), 0xFFB020),
    ("verde", crate::tr_noop!("Green"), 0x4CE06A),
    ("violeta", crate::tr_noop!("Violet"), 0xA77BFF),
    ("coral", "Coral", 0xFF6F59),
    ("azul", crate::tr_noop!("Blue"), 0x4D8DFF),
];

/// The skin with the config's accent color (`""` = the skin's own). The accent becomes text
/// and border over `bg` and `surface`, so it is lightened or darkened to 3:1 over both.
pub fn effective(base: &Skin, accent: &str) -> Skin {
    let mut s = base.clone();
    if let Some(&(_, _, c)) = ACCENTS.iter().find(|a| a.0 == accent) {
        s.accent = color::ensure_contrast(c, &[s.bg, s.surface], 3.0);
        s.accent_ink = color::ink_on(s.accent);
    }
    s
}

/// Generates, from the list of names, the colors a skin file (or a backdrop, as in
/// `color = "accent"`) can refer to by name.
macro_rules! color_fields {
    ($($f:ident),* $(,)?) => {
        /// Colors of a skin, by name (`bg`, `accent`…).
        pub const COLOR_FIELDS: &[&str] = &[$(stringify!($f)),*];
        impl Skin {
            pub fn color(&self, name: &str) -> Option<u32> {
                match name {
                    $(stringify!($f) => Some(self.$f),)*
                    _ => None,
                }
            }
            pub fn color_mut(&mut self, name: &str) -> Option<&mut u32> {
                match name {
                    $(stringify!($f) => Some(&mut self.$f),)*
                    _ => None,
                }
            }
        }
    };
}
color_fields!(
    bg, panel, edge, line, surface, surface_edge, field, field_edge, slot, ink, sub, dim, panel_ink, panel_sub, tag_ink,
    accent, accent_ink, accent2, hover, danger, bad,
);

/// Sizes of a skin, by name, with the range accepted in a file.
pub const NUM_FIELDS: &[(&str, f32, f32)] = &[
    ("chamfer", 0.0, 40.0),
    ("border", 0.0, 12.0),
    ("header_h", 32.0, 80.0),
    ("header_line", 0.0, 8.0),
    ("panel_top_h", 0.0, 12.0),
    ("footer_h", 0.0, 40.0),
    ("card_alpha", 0.5, 1.0),
    ("title_size", 10.0, 32.0),
    ("title_spacing", 0.0, 8.0),
];

impl Skin {
    /// Name to show, in the interface language. A file skin's own name passes through.
    pub fn name(&self) -> &'static str {
        crate::core::i18n::tr(self.label)
    }

    pub fn num_mut(&mut self, name: &str) -> Option<&mut f32> {
        Some(match name {
            "chamfer" => &mut self.chamfer,
            "border" => &mut self.border,
            "header_h" => &mut self.header_h,
            "header_line" => &mut self.header_line,
            "panel_top_h" => &mut self.panel_top_h,
            "footer_h" => &mut self.footer_h,
            "card_alpha" => &mut self.card_alpha,
            "title_size" => &mut self.title_size,
            "title_spacing" => &mut self.title_spacing,
            _ => return None,
        })
    }
}

fn rgb(c: u32) -> Color {
    Color::from_rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

thread_local! {
    /// The last skin applied to the hub (already with accent and text size): the other
    /// windows (e.g. an agent's detail) get the same one with `apply_current`.
    static CURRENT: std::cell::RefCell<Option<(Skin, String, f32)>> = const { std::cell::RefCell::new(None) };
}

/// Passes the skin to the hub and keeps it for the other windows; `name` is the app's shown
/// name and `text_scale` the text size (1.0 = the design's).
pub fn apply(ui: &HubWindow, s: &Skin, name: &str, text_scale: f32) {
    CURRENT.with(|c| *c.borrow_mut() = Some((s.clone(), name.to_string(), text_scale)));
    apply_to(ui, s, name, text_scale);
}

/// The last skin applied to the hub (with the accent), for windows that draw its backdrop.
pub fn current() -> Option<Skin> {
    CURRENT.with(|c| c.borrow().as_ref().map(|(s, _, _)| s.clone()))
}

/// Passes the last skin applied to the hub to another window (each Slint window has its
/// own globals). Before the hub, does nothing.
pub fn apply_current<W>(ui: &W)
where
    W: ComponentHandle,
    for<'a> SkinGlobal<'a>: slint::Global<'a, W>,
{
    if let Some((s, name, scale)) = CURRENT.with(|c| c.borrow().clone()) {
        apply_to(ui, &s, &name, scale);
    }
}

fn apply_to<W>(ui: &W, s: &Skin, name: &str, text_scale: f32)
where
    W: ComponentHandle,
    for<'a> SkinGlobal<'a>: slint::Global<'a, W>,
{
    let g = ui.global::<SkinGlobal>();
    g.set_text_scale(text_scale);
    g.set_bg(rgb(s.bg));
    g.set_panel(rgb(s.panel));
    g.set_panel_top(s.panel_top.map_or(Color::from_argb_u8(0, 0, 0, 0), rgb));
    g.set_edge(rgb(s.edge));
    g.set_edge_inner(s.edge_inner.map_or(Color::from_argb_u8(0, 0, 0, 0), rgb));
    g.set_line(rgb(s.line));
    g.set_surface(rgb(s.surface));
    g.set_surface_edge(rgb(s.surface_edge));
    g.set_field(rgb(s.field));
    g.set_field_edge(rgb(s.field_edge));
    g.set_slot(rgb(s.slot));
    g.set_ink(rgb(s.ink));
    g.set_sub(rgb(s.sub));
    g.set_dim(rgb(s.dim));
    g.set_panel_ink(rgb(s.panel_ink));
    g.set_panel_sub(rgb(s.panel_sub));
    g.set_tag_ink(rgb(s.tag_ink));
    g.set_accent(rgb(s.accent));
    g.set_accent_ink(rgb(s.accent_ink));
    g.set_accent2(rgb(s.accent2));
    g.set_hover(rgb(s.hover));
    g.set_danger(rgb(s.danger));
    g.set_danger_edge(rgb(mix(s.danger, s.bg, 0.35)));
    g.set_bad(rgb(s.bad));
    // edit mode: tones of the accent over the background
    g.set_edit_bg(rgb(mix(s.accent, s.bg, 0.08)));
    g.set_edit_line(rgb(mix(s.accent, s.bg, 0.4)));
    g.set_edit_ink(rgb(mix(s.accent, s.ink, 0.3)));
    g.set_edit_sub(rgb(mix(s.accent, s.ink, 0.55)));

    g.set_chamfer(s.chamfer);
    g.set_border(s.border);
    g.set_header_h(s.header_h);
    g.set_header_line(s.header_line);
    g.set_panel_top_h(s.panel_top_h);
    g.set_footer_h(s.footer_h);
    g.set_card_alpha(s.card_alpha);

    g.set_font_ui(s.font_ui.into());
    g.set_font_mono(s.font_mono.into());
    g.set_font_title(s.font_title.into());

    g.set_title(s.title.format(name).into());
    g.set_title_size(s.title_size);
    g.set_title_weight(s.title_weight);
    g.set_title_spacing(s.title_spacing);
    g.set_title_cursor(s.title_cursor);
    g.set_title_icon(s.title_icon.into());
    g.set_title_icon_cut(s.title_icon_cut.into());
    g.set_tag(
        match s.tag {
            Tag::Grid => "grid",
            Tag::Greeting => "greeting",
            Tag::None => "none",
        }
        .into(),
    );
    g.set_buttons(
        match s.buttons {
            Buttons::Icon => "icon",
            Buttons::Bracket => "bracket",
            Buttons::Chunky => "chunky",
        }
        .into(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mascot::themes;

    #[test]
    fn unique_keys_and_theme_and_backdrop_exist() {
        for (i, s) in BUILTIN.iter().enumerate() {
            assert!(BUILTIN.iter().skip(i + 1).all(|o| o.key != s.key), "{} repeated", s.key);
            assert!(themes::find(s.app_theme).is_some(), "{}: theme {} does not exist", s.key, s.app_theme);
            assert!(backdrop::find(s.backdrop).is_some(), "{}: backdrop {} does not exist", s.key, s.backdrop);
            assert!(FONTS.contains(&s.font_ui) && FONTS.contains(&s.font_mono) && FONTS.contains(&s.font_title));
        }
    }

    #[test]
    fn unknown_falls_back_to_the_first() {
        assert_eq!(get("does-not-exist").key, BUILTIN[0].key);
        assert_eq!(index_of("noite"), 3);
    }

    #[test]
    fn title_follows_the_name() {
        assert_eq!(TitleStyle::Upper.format("MiniUtils"), "MINIUTILS");
        assert_eq!(TitleStyle::Plain.format("Den"), "Den");
        assert_eq!(TitleStyle::Prompt.format("My Home"), "my-home@tray:~$");
    }

    #[test]
    fn chosen_accent_stays_readable() {
        let paper = get("aconchego");
        // no choice: the skin's own
        assert_eq!(effective(paper, "").accent, paper.accent);
        // cyan on light paper darkens to 3:1
        let e = effective(paper, "ciano");
        assert!(color::contrast(e.accent, e.bg) >= 3.0 && color::contrast(e.accent, e.surface) >= 3.0);
        assert!(color::contrast(e.accent_ink, e.accent) >= 4.5);
        // on the dark Neon, cyan already works
        assert_eq!(effective(get("neon"), "ciano").accent, 0x3DF2FF);
    }

    #[test]
    fn fields_by_name() {
        let mut s = get("neon").clone();
        assert_eq!(s.color("accent"), Some(0x3DF2FF));
        assert_eq!(COLOR_FIELDS.len(), 21);
        for f in COLOR_FIELDS {
            assert!(s.color_mut(f).is_some(), "{f}");
        }
        for (f, _, _) in NUM_FIELDS {
            assert!(s.num_mut(f).is_some(), "{f}");
        }
    }
}
