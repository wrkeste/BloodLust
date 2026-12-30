//! The six themes, and what a view has to know to draw itself: [`Look`].
//!
//! A colour is named by what it is for and never by what it looks like. Blood is only for what is
//! alive: progress, speed, what is chosen, the one main action.

use std::sync::Arc;

use rune::{Color, Cx};

use crate::motion::{Motion, Pace};

/// The palettes, in the order they are offered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Palette {
    /// Near-black oxblood, crimson and silver.
    #[default]
    Sanguine,
    /// Black, bone and grey, and one red.
    Nosferatu,
    /// Black violet, rose and pale gold.
    Carmilla,
    /// Blue black, deep red and old gold.
    MidnightMass,
    /// Parchment, ink and blood.
    Daywalker,
    /// Charred red, hammered bronze and ember gold.
    Olympus,
}

impl Palette {
    pub const ALL: [Self; 6] = [
        Self::Sanguine,
        Self::Nosferatu,
        Self::Carmilla,
        Self::MidnightMass,
        Self::Daywalker,
        Self::Olympus,
    ];

    /// How the settings write it.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Sanguine => "sanguine",
            Self::Nosferatu => "nosferatu",
            Self::Carmilla => "carmilla",
            Self::MidnightMass => "midnightMass",
            Self::Daywalker => "daywalker",
            Self::Olympus => "olympus",
        }
    }

    /// How a person reads it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Sanguine => "Sanguine",
            Self::Nosferatu => "Nosferatu",
            Self::Carmilla => "Carmilla",
            Self::MidnightMass => "Midnight Mass",
            Self::Daywalker => "Daywalker",
            Self::Olympus => "Olympus",
        }
    }

    /// The palette that the settings call `key`. `system`, and what nobody knows, goes with the
    /// light or the dark of the system.
    pub fn named(key: &str, dark: bool) -> Self {
        let known = Self::ALL.into_iter().find(|one| one.key() == key);
        known.unwrap_or(if dark {
            Self::Sanguine
        } else {
            Self::Daywalker
        })
    }

    pub const fn is_dark(self) -> bool {
        !matches!(self, Self::Daywalker)
    }

    pub fn theme(self) -> Theme {
        match self {
            Self::Sanguine => SANGUINE.theme(self),
            Self::Nosferatu => NOSFERATU.theme(self),
            Self::Carmilla => CARMILLA.theme(self),
            Self::MidnightMass => MIDNIGHT_MASS.theme(self),
            Self::Daywalker => DAYWALKER.theme(self),
            Self::Olympus => OLYMPUS.theme(self),
        }
    }
}

/// All colours of a window by role. Every ink can be read (WCAG AA) on every surface it is meant
/// for, which the tests hold it to.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub palette: Palette,
    /// The window itself.
    pub ground: Color,
    /// Deeper than the ground: the rail, the head of the window.
    pub vault: Color,
    /// A panel on the ground.
    pub slab: Color,
    /// What floats over everything: menus, dialogs, toasts.
    pub ledge: Color,
    /// What is sunk in: fields, tracks, slots.
    pub well: Color,

    /// Text, the quieter second line, and the quietest that is still read.
    pub ink: Color,
    pub ink_soft: Color,
    pub ink_faint: Color,
    /// Titles and the words engraved on metal.
    pub title: Color,

    /// The living colour: fills, its light and its dark, and the ink on it.
    pub blood: Color,
    pub blood_bright: Color,
    pub blood_deep: Color,
    pub on_blood: Color,
    /// Blood that is read as text or as a small sign.
    pub blood_ink: Color,

    /// Metal from its darkest crevice to its highlight.
    pub metal: [Color; 5],
    /// The stone behind everything, from its deepest place to its lightest.
    pub marble: [Color; 2],
    /// The same of the cracked stone under a dialog.
    pub stone: [Color; 2],
    /// A hairline between things, and a stronger one around a control.
    pub hair: Color,
    pub line: Color,

    /// Something was lost, and something needs care. Both are inks.
    pub wound: Color,
    pub omen: Color,

    /// The dark that lies over a page behind a dialog.
    pub scrim: Color,
    pub shadow: Color,
}

impl Theme {
    pub const fn is_dark(&self) -> bool {
        self.palette.is_dark()
    }

    /// Metal as a line is drawn with it.
    pub const fn silver(&self) -> Color {
        self.metal[2]
    }

    /// The three inks for what is dark in every theme: a well, a plate of stone, a hilt.
    pub fn bone(&self) -> [Color; 3] {
        if self.is_dark() {
            [self.ink, self.ink_soft, self.ink_faint]
        } else {
            [SANGUINE.ink, SANGUINE.ink_soft, SANGUINE.ink_faint].map(Color::srgb)
        }
    }
}

/// A palette as it is written down.
struct Book {
    ground: u32,
    vault: u32,
    slab: u32,
    ledge: u32,
    well: u32,
    ink: u32,
    ink_soft: u32,
    ink_faint: u32,
    title: u32,
    blood: u32,
    blood_bright: u32,
    blood_deep: u32,
    on_blood: u32,
    blood_ink: u32,
    metal: [u32; 5],
    hair: u32,
    line: u32,
    wound: u32,
    omen: u32,
    /// The deepest and the lightest of the stone behind everything.
    marble: [u32; 2],
    /// The same of the cracked stone under a dialog.
    stone: [u32; 2],
    /// How dark it is behind a dialog.
    scrim: f32,
    shadow: f32,
}

const SANGUINE: Book = Book {
    ground: 0x0c_0c0d,
    vault: 0x07_0607,
    slab: 0x13_1214,
    ledge: 0x1c_1b1d,
    well: 0x05_0405,
    ink: 0xef_ded0,
    ink_soft: 0xb8_a998,
    ink_faint: 0x93_867a,
    title: 0xf6_e8d6,
    blood: 0x8f_0808,
    blood_bright: 0xd4_1a16,
    blood_deep: 0x43_0405,
    on_blood: 0xfc_f3e2,
    blood_ink: 0xe8_584a,
    metal: [0x17_120f, 0x3f_342e, 0x80_6a54, 0xb9_a088, 0xf6_ead8],
    hair: 0x2b_231f,
    line: 0x57_4a3f,
    wound: 0xef_6f5c,
    omen: 0xd9_a650,
    marble: [0x04_0405, 0x36_3638],
    stone: [0x06_0202, 0x4e_1a10],
    scrim: 0.72,
    shadow: 0.7,
};

const NOSFERATU: Book = Book {
    ground: 0x09_0909,
    vault: 0x05_0505,
    slab: 0x11_1110,
    ledge: 0x1b_1b1a,
    well: 0x03_0303,
    ink: 0xec_e8de,
    ink_soft: 0xae_aba2,
    ink_faint: 0x88_857d,
    title: 0xf5_f1e6,
    blood: 0x7e_0a0a,
    blood_bright: 0xc4_1c18,
    blood_deep: 0x36_0505,
    on_blood: 0xff_f8f0,
    blood_ink: 0xe0_605a,
    metal: [0x11_1110, 0x43_423d, 0x8d_8a80, 0xd3_cfc2, 0xff_fdf5],
    hair: 0x2a_2a28,
    line: 0x57_5650,
    wound: 0xff_7b69,
    omen: 0xd9_bb74,
    marble: [0x04_0504, 0x3a_3c3a],
    stone: [0x06_0404, 0x8a_5a4c],
    scrim: 0.74,
    shadow: 0.7,
};

const CARMILLA: Book = Book {
    ground: 0x10_090c,
    vault: 0x0a_0407,
    slab: 0x1a_1014,
    ledge: 0x27_181e,
    well: 0x08_0305,
    ink: 0xf3_e8ee,
    ink_soft: 0xc0_a8ae,
    ink_faint: 0x99_8188,
    title: 0xfa_eeda,
    blood: 0x86_0b24,
    blood_bright: 0xc4_1e3c,
    blood_deep: 0x3b_0612,
    on_blood: 0xff_f3ef,
    blood_ink: 0xec_6474,
    metal: [0x1b_130f, 0x62_4c38, 0xae_9068, 0xe8_d2a6, 0xff_f8e2],
    hair: 0x36_222a,
    line: 0x66_4c55,
    wound: 0xff_8074,
    omen: 0xe9_bd6c,
    marble: [0x07_0406, 0x40_343a],
    stone: [0x08_0305, 0x6e_2636],
    scrim: 0.72,
    shadow: 0.66,
};

const MIDNIGHT_MASS: Book = Book {
    ground: 0x07_0a12,
    vault: 0x04_060b,
    slab: 0x0d_131e,
    ledge: 0x16_1e2d,
    well: 0x03_0509,
    ink: 0xe9_e7df,
    ink_soft: 0xa3_acbb,
    ink_faint: 0x7f_8899,
    title: 0xf6_e9c6,
    blood: 0x8a_0a12,
    blood_bright: 0xcf_2023,
    blood_deep: 0x35_050b,
    on_blood: 0xff_f6ec,
    blood_ink: 0xea_6058,
    metal: [0x16_1107, 0x55_421d, 0x9d_7e3f, 0xdc_bd72, 0xff_f3cb],
    hair: 0x20_2a3b,
    line: 0x4a_5870,
    wound: 0xff_7f6e,
    omen: 0xe5_b75c,
    marble: [0x03_0509, 0x2d_3646],
    stone: [0x04_040a, 0x84_4040],
    scrim: 0.72,
    shadow: 0.7,
};

const DAYWALKER: Book = Book {
    ground: 0xe8_dec8,
    vault: 0xdc_cfb4,
    slab: 0xf2_ead8,
    ledge: 0xfa_f5e8,
    well: 0xfd_faf1,
    ink: 0x24_1814,
    ink_soft: 0x56_463d,
    ink_faint: 0x62_5146,
    title: 0x1b_100d,
    blood: 0x9e_0f1b,
    blood_bright: 0xc8_1f2c,
    blood_deep: 0x5c_0a12,
    on_blood: 0xff_f8f0,
    blood_ink: 0x96_0d18,
    metal: [0x14_0e0c, 0x3b_302b, 0x6f_6058, 0xb0_a092, 0xfb_f4e6],
    hair: 0xcd_bfa2,
    line: 0x91_8069,
    wound: 0x9c_2412,
    omen: 0x78_4f08,
    marble: [0x6e_5836, 0xf7_efde],
    stone: [0x6e_5836, 0xf7_efde],
    scrim: 0.45,
    shadow: 0.28,
};

const OLYMPUS: Book = Book {
    ground: 0x0e_0705,
    vault: 0x08_0403,
    slab: 0x18_0c08,
    ledge: 0x23_120b,
    well: 0x05_0201,
    ink: 0xf2_e2c4,
    ink_soft: 0xc4_a987,
    ink_faint: 0xa1_8a6e,
    title: 0xff_d98a,
    blood: 0x8c_1206,
    blood_bright: 0xe0_3a12,
    blood_deep: 0x40_0803,
    on_blood: 0xff_f1d6,
    blood_ink: 0xf2_6a3c,
    metal: [0x1a_0d06, 0x52_2e12, 0xa3_6a2c, 0xdd_a84e, 0xff_eab0],
    hair: 0x3a_2114,
    line: 0x75_4a27,
    wound: 0xff_7a5c,
    omen: 0xf0_b13e,
    marble: [0x07_0302, 0x4a_2c1c],
    stone: [0x08_0201, 0x7a_2a0e],
    scrim: 0.74,
    shadow: 0.72,
};

impl Book {
    fn theme(&self, palette: Palette) -> Theme {
        let color = Color::srgb;
        Theme {
            palette,
            ground: color(self.ground),
            vault: color(self.vault),
            slab: color(self.slab),
            ledge: color(self.ledge),
            well: color(self.well),
            ink: color(self.ink),
            ink_soft: color(self.ink_soft),
            ink_faint: color(self.ink_faint),
            title: color(self.title),
            blood: color(self.blood),
            blood_bright: color(self.blood_bright),
            blood_deep: color(self.blood_deep),
            on_blood: color(self.on_blood),
            blood_ink: color(self.blood_ink),
            metal: self.metal.map(color),
            marble: self.marble.map(color),
            stone: self.stone.map(color),
            hair: color(self.hair),
            line: color(self.line),
            wound: color(self.wound),
            omen: color(self.omen),
            scrim: Color::BLACK.alpha(self.scrim),
            shadow: Color::BLACK.alpha(self.shadow),
        }
    }
}

/// What the system and the window say, before the settings have their word.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Around {
    pub dark: bool,
    /// The window in points.
    pub size: (f32, f32),
    /// Pixels of the display to a point, with the zoom of the view in it.
    pub pixels: f32,
    pub reduced_motion: bool,
    /// A graphics card draws the window. Without one, liquids are plain pictures: a window that
    /// asks for a card would wait for it, and there may be none.
    pub liquid: bool,
    /// The window that a person works in.
    pub active: bool,
    /// Nobody is pulling at the window: it keeps this size for a while.
    pub settled: bool,
}

impl Around {
    /// Ask after `Cx::zoom` has been set, so that sizes and pixels are those of the zoomed view.
    pub fn of<S: 'static>(cx: &Cx<S>) -> Self {
        Self {
            dark: cx.system_dark(),
            size: cx.window_size(),
            pixels: cx.env().scale,
            reduced_motion: cx.system_reduced_motion(),
            liquid: cx.render_tier().is_some_and(rune::RenderTier::is_hardware),
            active: cx.window_focused(),
            settled: true,
        }
    }
}

/// How wide the window is, which decides how a page is laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Breadth {
    /// Under 720 points: one column, the places at the foot.
    Narrow,
    /// A rail of signs, and the detail slides over the list.
    Medium,
    /// From 1100 points: a rail with words, the list and the detail beside each other.
    Wide,
}

impl Breadth {
    pub fn of(width: f32) -> Self {
        if width < 720.0 {
            Self::Narrow
        } else if width < 1100.0 {
            Self::Medium
        } else {
            Self::Wide
        }
    }
}

/// What a view has to know to draw itself. Cheap to clone, so that it can go into closures.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub theme: Arc<Theme>,
    pub width: f32,
    pub height: f32,
    pub pixels: f32,
    pub motion: Motion,
    /// Whether shaders may be used: see [`Around::liquid`].
    pub liquid: bool,
    /// What moves by itself may do so. Else it stands, or moves on when something else changes:
    /// nobody looks on, or every picture costs the processor.
    pub flows: bool,
    /// See [`Around::settled`].
    pub settled: bool,
}

impl Look {
    /// `theme` and `motion` are the words of the settings.
    pub fn new(theme: &str, motion: &str, around: &Around) -> Self {
        let palette = Palette::named(theme, around.dark);
        let motion = Motion::new(Pace::named(motion, around.reduced_motion));
        Self {
            theme: Arc::new(palette.theme()),
            width: around.size.0,
            height: around.size.1,
            pixels: around.pixels,
            motion,
            liquid: around.liquid,
            flows: around.liquid && around.active && motion.is_alive(),
            settled: around.settled,
        }
    }

    pub fn breadth(&self) -> Breadth {
        Breadth::of(self.width)
    }

    /// The window in pixels of the display.
    pub(crate) fn window(&self) -> [u32; 2] {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "at most a few thousand"
        )]
        [self.width, self.height].map(|own| (own * self.pixels).round().clamp(1.0, 16384.0) as u32)
    }

    /// One pixel of the display, in points: the finest line there is.
    pub fn hairline(&self) -> f32 {
        1.0 / self.pixels.max(1.0).floor()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: f32 = 4.5;
    /// What is seen and not read: the edge of a control, a sign.
    const SEEN: f32 = 3.0;

    /// The contrast of two colours, from 1 to 21 (WCAG 2).
    fn contrast(one: Color, other: Color) -> f32 {
        let (one, other) = (one.luminance() + 0.05, other.luminance() + 0.05);
        one.max(other) / one.min(other)
    }

    #[test]
    fn every_ink_can_be_read_where_it_is_written() {
        for palette in Palette::ALL {
            let theme = palette.theme();
            let surfaces = [
                theme.ground,
                theme.vault,
                theme.slab,
                theme.ledge,
                theme.well,
            ];
            let inks = [
                ("ink", theme.ink),
                ("soft", theme.ink_soft),
                ("faint", theme.ink_faint),
                ("title", theme.title),
                ("blood", theme.blood_ink),
                ("wound", theme.wound),
                ("omen", theme.omen),
            ];
            for (name, ink) in inks {
                for surface in surfaces {
                    let found = contrast(ink, surface);
                    assert!(found >= TEXT, "{palette:?}: {name} has {found:.2}");
                }
            }
            for blood in [theme.blood, theme.blood_deep] {
                assert!(contrast(theme.on_blood, blood) >= TEXT, "{palette:?}");
            }
            // The bed of a well is nearly black in every theme.
            let well = SANGUINE.theme(palette).well;
            for bone in theme.bone() {
                assert!(contrast(bone, well) >= TEXT, "{palette:?}");
            }
        }
    }

    #[test]
    fn what_is_only_seen_can_be_seen() {
        for palette in Palette::ALL {
            let theme = palette.theme();
            for surface in [theme.ground, theme.slab, theme.vault] {
                assert!(contrast(theme.silver(), surface) >= SEEN, "{palette:?}");
                assert!(contrast(theme.blood_bright, surface) >= SEEN, "{palette:?}");
            }
        }
    }

    #[test]
    fn a_theme_is_found_by_its_name() {
        for palette in Palette::ALL {
            assert_eq!(Palette::named(palette.key(), true), palette);
            assert_eq!(Palette::named(palette.key(), false), palette);
        }
        assert_eq!(Palette::named("system", true), Palette::Sanguine);
        assert_eq!(Palette::named("system", false), Palette::Daywalker);
        assert!(!Palette::named("system", false).is_dark());
    }

    #[test]
    fn metal_goes_from_dark_to_light() {
        for palette in Palette::ALL {
            let metal = palette.theme().metal;
            assert!(metal.is_sorted_by(|a, b| a.luminance() < b.luminance()));
        }
    }
}
