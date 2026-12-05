//! Color themes (ported from CyberDock). Each theme paints the mascot and the HUD.
//!
//! The built-in ones live in `BUILTIN`; the user's come from `<themes folder>/<key>.toml`
//! (see `skin::user`) and are added through `set_extra`. Listing and lookup go through
//! `all`/`get`/`find`.

use std::sync::RwLock;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    /// Persisted in the config: never rename a built-in key.
    pub key: &'static str,
    /// Display name in English (`tr_noop!`), shown through [`Theme::name`]. A theme read from
    /// a file carries the user's own name here.
    pub label: &'static str,
    // mascot
    pub fur: u32,
    pub visor: u32,
    pub outline: u32,
    pub ear: u32,
    pub blush: u32,
    // states
    pub ok: u32,
    pub warn: u32,
    pub alarm: u32,
    pub sleep: u32,
    // HUD
    pub bg0: u32,
    pub bg1: u32,
    pub text: u32,
    pub sub: u32,
    pub muted: u32,
}

pub static BUILTIN: &[Theme] = &[
    Theme {
        key: "neon",
        label: crate::tr_noop!("Neon (magenta / cyan)"),
        fur: 0xff2bd6, visor: 0x00f0ff, outline: 0x12061f, ear: 0xffd1f5, blush: 0xff8fc8,
        ok: 0x39ff14, warn: 0xfff200, alarm: 0xff1744, sleep: 0x7a5cff,
        bg0: 0x14062a, bg1: 0x05020c, text: 0xf2e9ff, sub: 0x8f7bb3, muted: 0x5a4a78,
    },
    Theme {
        key: "matrix",
        label: crate::tr_noop!("Matrix (terminal green)"),
        fur: 0x00c853, visor: 0xb6ff00, outline: 0x001a06, ear: 0xa5ffb0, blush: 0x7dff9b,
        ok: 0x00ff41, warn: 0xe6ff00, alarm: 0xff3b30, sleep: 0x2e7d32,
        bg0: 0x021a08, bg1: 0x000400, text: 0xd7ffd9, sub: 0x5fae6a, muted: 0x2f5e37,
    },
    Theme {
        key: "synthwave",
        label: crate::tr_noop!("Synthwave (purple / orange)"),
        fur: 0x7b2cff, visor: 0xff8a00, outline: 0x10002a, ear: 0xffb3e6, blush: 0xff6ec7,
        ok: 0x00e5ff, warn: 0xffd600, alarm: 0xff1f5a, sleep: 0x4527a0,
        bg0: 0x1a0633, bg1: 0x0b0016, text: 0xffe8ff, sub: 0xb38bd9, muted: 0x5e3b85,
    },
    Theme {
        key: "vaporwave",
        // the same in every language
        label: "Vaporwave (pastel)",
        fur: 0xff9ecf, visor: 0x7df9ff, outline: 0x2a1035, ear: 0xffffff, blush: 0xffb6d9,
        ok: 0x8affc1, warn: 0xfff59d, alarm: 0xff5c8a, sleep: 0xb39ddb,
        bg0: 0x2b1b3d, bg1: 0x120a1f, text: 0xfff0fb, sub: 0xc7a8e0, muted: 0x6e5a85,
    },
    Theme {
        key: "akira",
        label: crate::tr_noop!("Akira (red / white)"),
        fur: 0xff2a2a, visor: 0xf5f5f5, outline: 0x120000, ear: 0xffc2c2, blush: 0xff8080,
        ok: 0x00e676, warn: 0xffc400, alarm: 0xffea00, sleep: 0x8e8e8e,
        bg0: 0x1a0505, bg1: 0x050101, text: 0xffecec, sub: 0xc48a8a, muted: 0x6b3a3a,
    },
    Theme {
        key: "ghost",
        label: crate::tr_noop!("Ghost (ice blue)"),
        fur: 0x4fc3f7, visor: 0xe0f7ff, outline: 0x021627, ear: 0xffffff, blush: 0x9be7ff,
        ok: 0x64ffda, warn: 0xffe57f, alarm: 0xff5252, sleep: 0x5c7c99,
        bg0: 0x061a2b, bg1: 0x01070d, text: 0xe8f6ff, sub: 0x7fa7c4, muted: 0x3b5a73,
    },
    // light: paper and terracotta
    Theme {
        key: "aconchego",
        label: crate::tr_noop!("Cozy (paper / terracotta)"),
        fur: 0xc0602f, visor: 0x3f6b3a, outline: 0x3e2a1e, ear: 0xf4e6cc, blush: 0xf28ca0,
        ok: 0x3f8a3a, warn: 0xb87514, alarm: 0xb4322a, sleep: 0x8a6e58,
        bg0: 0xfbf1de, bg1: 0xf1dfc0, text: 0x3e2a1e, sub: 0x6f5a4a, muted: 0xb8936a,
    },
    Theme {
        key: "noite",
        label: crate::tr_noop!("Night (blue / amber)"),
        fur: 0xff6fb5, visor: 0xffc46b, outline: 0x0c1024, ear: 0xf3ebd0, blush: 0xff9ec8,
        ok: 0x6be3a4, warn: 0xffc46b, alarm: 0xff5c6c, sleep: 0x6b78c4,
        bg0: 0x151b3d, bg1: 0x0c1024, text: 0xe4e8ff, sub: 0xb9c2f0, muted: 0x3b4578,
    },
    // well-known editor palettes (each with the window skin of the same key)
    Theme {
        key: "gruvbox",
        label: "Gruvbox Dark",
        fur: 0xFE8019, visor: 0x83A598, outline: 0x1D2021, ear: 0xEBDBB2, blush: 0xD3869B,
        ok: 0xB8BB26, warn: 0xFABD2F, alarm: 0xFB4934, sleep: 0x928374,
        bg0: 0x282828, bg1: 0x1D2021, text: 0xEBDBB2, sub: 0xA89984, muted: 0x504945,
    },
    Theme {
        key: "catppuccin",
        label: "Catppuccin Mocha",
        fur: 0xCBA6F7, visor: 0x89B4FA, outline: 0x11111B, ear: 0xCDD6F4, blush: 0xF5C2E7,
        ok: 0xA6E3A1, warn: 0xF9E2AF, alarm: 0xF38BA8, sleep: 0x7F849C,
        bg0: 0x1E1E2E, bg1: 0x11111B, text: 0xCDD6F4, sub: 0xBAC2DE, muted: 0x45475A,
    },
    Theme {
        key: "nord",
        label: "Nord",
        fur: 0x88C0D0, visor: 0x5E81AC, outline: 0x242933, ear: 0xECEFF4, blush: 0xB48EAD,
        ok: 0xA3BE8C, warn: 0xEBCB8B, alarm: 0xBF616A, sleep: 0x7B88A1,
        bg0: 0x2E3440, bg1: 0x242933, text: 0xECEFF4, sub: 0xD8DEE9, muted: 0x434C5E,
    },
    Theme {
        key: "rose-pine",
        label: "Rosé Pine",
        fur: 0xEBBCBA, visor: 0x9CCFD8, outline: 0x12101A, ear: 0xE0DEF4, blush: 0xC4A7E7,
        ok: 0x9CCFD8, warn: 0xF6C177, alarm: 0xEB6F92, sleep: 0x6E6A86,
        bg0: 0x191724, bg1: 0x12101A, text: 0xE0DEF4, sub: 0x908CAA, muted: 0x403D52,
    },
    Theme {
        key: "everforest",
        label: "Everforest Dark",
        fur: 0xA7C080, visor: 0x7FBBB3, outline: 0x232A2E, ear: 0xD3C6AA, blush: 0xD699B6,
        ok: 0xA7C080, warn: 0xDBBC7F, alarm: 0xE67E80, sleep: 0x859289,
        bg0: 0x2D353B, bg1: 0x232A2E, text: 0xD3C6AA, sub: 0x9DA9A0, muted: 0x475258,
    },
    Theme {
        key: "kanagawa",
        label: "Kanagawa Wave",
        fur: 0xFFA066, visor: 0x7E9CD8, outline: 0x16161D, ear: 0xDCD7BA, blush: 0x957FB8,
        ok: 0x98BB6C, warn: 0xE6C384, alarm: 0xFF5D62, sleep: 0x727169,
        bg0: 0x1F1F28, bg1: 0x16161D, text: 0xDCD7BA, sub: 0xC8C093, muted: 0x363646,
    },
    Theme {
        key: "tokyonight",
        label: "Tokyo Night",
        fur: 0x7AA2F7, visor: 0x7DCFFF, outline: 0x16161E, ear: 0xC0CAF5, blush: 0xBB9AF7,
        ok: 0x9ECE6A, warn: 0xE0AF68, alarm: 0xF7768E, sleep: 0x565F89,
        bg0: 0x1A1B26, bg1: 0x16161E, text: 0xC0CAF5, sub: 0xA9B1D6, muted: 0x414868,
    },
];

/// Themes read from files (after the built-in ones). Each reload leaks the previous ones:
/// they are few and small (~100 bytes), and the screens hold `&'static Theme`.
static EXTRA: RwLock<Vec<&'static Theme>> = RwLock::new(Vec::new());

/// Replaces the themes read from files.
pub fn set_extra(list: Vec<Theme>) {
    let leaked = list.into_iter().map(|t| &*Box::leak(Box::new(t))).collect();
    if let Ok(mut extra) = EXTRA.write() {
        *extra = leaked;
    }
}

/// Every theme: the built-in ones, then the ones from files.
pub fn all() -> Vec<&'static Theme> {
    let extra = EXTRA.read().map(|e| e.clone()).unwrap_or_default();
    BUILTIN.iter().chain(extra).collect()
}

pub fn find(key: &str) -> Option<&'static Theme> {
    if let Some(t) = BUILTIN.iter().find(|t| t.key == key) {
        return Some(t);
    }
    EXTRA.read().ok()?.iter().copied().find(|t| t.key == key)
}

/// The theme `key`, or the first one if it doesn't exist (a theme file that went away).
pub fn get(key: &str) -> &'static Theme {
    find(key).unwrap_or(&BUILTIN[0])
}

/// Color names, as in the theme `.toml` files and in the table of DESIGN.md.
pub const COLOR_FIELDS: &[&str] =
    &["fur", "visor", "outline", "ear", "blush", "ok", "warn", "alarm", "sleep", "bg0", "bg1", "text", "sub", "muted"];

impl Theme {
    /// Name to show, in the interface language. A file theme's own name passes through.
    pub fn name(&self) -> &'static str {
        crate::core::i18n::tr(self.label)
    }

    /// The color called `name` (one of `COLOR_FIELDS`), for the file reader.
    pub fn color_mut(&mut self, name: &str) -> Option<&mut u32> {
        Some(match name {
            "fur" => &mut self.fur,
            "visor" => &mut self.visor,
            "outline" => &mut self.outline,
            "ear" => &mut self.ear,
            "blush" => &mut self.blush,
            "ok" => &mut self.ok,
            "warn" => &mut self.warn,
            "alarm" => &mut self.alarm,
            "sleep" => &mut self.sleep,
            "bg0" => &mut self.bg0,
            "bg1" => &mut self.bg1,
            "text" => &mut self.text,
            "sub" => &mut self.sub,
            "muted" => &mut self.muted,
            _ => return None,
        })
    }
}
