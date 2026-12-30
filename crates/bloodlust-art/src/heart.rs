//! The heart: a glass orb full of blood in a thorned setting. Its level is how much of all that
//! runs is there, and it beats faster the more comes in.

use std::sync::LazyLock;

use rune::{Color, El, ElementShader, Live, ShaderSpec};

use crate::forged::{Forged, forged};
use crate::outline::over_all;
use crate::theme::Look;
use crate::tide::Tide;

/// What the heart shows. Its numbers are live: a new one moves the blood and runs no view.
#[derive(Clone, Copy, Debug)]
pub struct Heart<'a> {
    /// How full it is, from 0 to 1.
    pub level: &'a Live<f32>,
    /// How fast it goes, from 0 to 1 of what this line has ever done.
    pub pace: &'a Live<f32>,
    pub tide: &'a Tide,
    /// Something flows. A heart that is not alive is dark, still, and costs nothing.
    pub alive: bool,
}

const SETTING: Forged = forged!("orb-setting", 192.0, 192.0);
/// The same for a small place: fewer marks, a stronger ring and fangs.
const SMALL: Forged = forged!("orb-setting-small", 192.0, 192.0);
const LIGHT: Forged = forged!("orb-light", 120.0, 120.0);

/// How much of a heart's width is glass: its setting takes the rest.
pub const GLASS: f32 = 1.0 / 1.6;

/// The heart, `size` points high and wide with its setting.
pub fn heart(look: &Look, key: &str, label: &str, heart: Heart<'_>, size: f32) -> El {
    let orb = size * GLASS;
    let at = (size - orb) * 0.5;
    let setting = if size < 110.0 { SMALL } else { SETTING };
    rune::el()
        .key(key.to_owned())
        .size(size, size)
        .shrink_by(0.0)
        .role("meter")
        .label(label.to_owned())
        .child(ball(look, heart, orb).absolute(at, at))
        .child(setting.el(look, size).absolute(0.0, 0.0))
}

const RING: Forged = forged!("olympus-ring", 192.0, 192.0);
/// The glass inside the ring, as a part of its width.
const WITHIN: f32 = 0.39;

/// The same blood in a chained bronze ring, for the Olympus theme.
pub fn medallion(look: &Look, key: &str, label: &str, heart: Heart<'_>, size: f32) -> El {
    let orb = size * WITHIN;
    let at = (size - orb) * 0.5;
    rune::el()
        .key(key.to_owned())
        .size(size, size)
        .shrink_by(0.0)
        .role("meter")
        .label(label.to_owned())
        .child(ball(look, heart, orb).absolute(at, at))
        .child(RING.el(look, size).absolute(0.0, 0.0))
}

/// The ball of glass with the blood in it, `orb` points wide, without any setting.
pub(crate) fn ball(look: &Look, heart: Heart<'_>, orb: f32) -> El {
    let theme = &look.theme;
    rune::el()
        .size(orb, orb)
        .radius(orb * 0.5)
        // What is empty is dark, and darkest at the glass.
        .fill(theme.vault)
        .radial_gradient(
            [0.5, 0.44],
            orb * 0.55,
            [
                (0.0, theme.blood_deep.mix(theme.vault, 0.72)),
                (0.7, theme.vault),
                (1.0, theme.vault.mix(Color::BLACK, 0.7)),
            ],
        )
        .child(blood(look, heart).absolute(0.0, 0.0).size(orb, orb))
        .child(LIGHT.el(look, orb).absolute(0.0, 0.0))
}

/// The blood alone, in all the room it is given. It is drawn plainly, and a shader makes a liquid
/// of that where there is a graphics card.
fn blood(look: &Look, heart: Heart<'_>) -> El {
    let [deep, own, bright] = colors(look, heart.alive);
    let level = |less: f32| {
        rune::el()
            .pin(Some(0.0), Some(less), Some(0.0), Some(0.0))
            .origin(0.5, 1.0)
            .live_h_frac(heart.level.smooth_with(look.motion.liquid))
    };
    let fill = level(0.0).gradient(own, deep);
    let liquid = over_all(rune::el());
    let liquid = match shader(look, heart) {
        Some(shader) => liquid.child(fill).shader(shader),
        // The surface as a bright line, with the blood under it.
        None => liquid
            .child(level(0.0).fill(bright))
            .child(level(2.0).gradient(own, deep)),
    };
    rune::el().radius(1000.0).clip_rounded(1000.0).child(liquid)
}

/// The colours of the blood, dark to bright. In a heart that rests it has gone cold.
fn colors(look: &Look, alive: bool) -> [Color; 3] {
    let theme = &look.theme;
    if alive {
        return [theme.blood_deep, theme.blood, theme.blood_bright];
    }
    let cold = theme.blood_deep.mix(theme.well, 0.55);
    [cold.mix(theme.well, 0.5), cold, theme.blood_deep]
}

/// What makes a liquid of the plain blood. It moves only when its tide does, so it never asks for
/// a frame.
fn shader(look: &Look, heart: Heart<'_>) -> Option<ElementShader> {
    static LIQUID: LazyLock<ShaderSpec> =
        LazyLock::new(|| ShaderSpec::new(include_str!("heart.wgsl")));
    let alive = heart.alive && look.motion.is_alive();
    let [deep, own, bright] = colors(look, heart.alive);
    look.liquid.then(|| {
        ElementShader::new(&*LIQUID)
            .live_f32(heart.pace)
            .uniform_f32(if alive { 1.0 } else { 0.0 })
            .uniform_color(deep)
            .uniform_color(own)
            .uniform_color(bright)
            .live_f32(&heart.tide.time)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Around;

    #[test]
    fn without_a_graphics_card_nothing_asks_for_one() {
        let (level, pace, tide) = (Live::new(0.5), Live::new(0.5), Tide::default());
        let heart = Heart {
            level: &level,
            pace: &pace,
            tide: &tide,
            alive: true,
        };
        for liquid in [false, true] {
            let around = Around {
                dark: true,
                size: (800.0, 600.0),
                pixels: 1.0,
                reduced_motion: false,
                liquid,
                active: true,
                settled: true,
            };
            let look = Look::new("sanguine", "full", &around);
            assert_eq!(shader(&look, heart).is_some(), liquid);
        }
    }
}
