//! Metal, stone and glass: pictures that `assets/forge` models and renders, toned for the theme
//! and brought to the pixels of the screen once. From then on they are pictures like any other:
//! they cost nothing to stand there, and look the same with and without a graphics card.

use std::sync::{Arc, Mutex, PoisonError};

use rune::color::extended_srgb_encode;
use rune::{Color, El, Pixels};
use rune_codecs::DecodeLimits;
use rune_codecs::png::decode_rgba8;

use crate::outline::over_all;
use crate::theme::{Look, Palette};

/// A picture of the forge.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Forged {
    pub(crate) name: &'static str,
    pub(crate) png: &'static [u8],
    /// How large it is meant to be, in points.
    pub(crate) size: [f32; 2],
    pub(crate) laid: Laid,
}

/// How a picture continues beside itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Laid {
    Once,
    /// It goes on with its own mirror image, so that no seam shows.
    Across,
    Down,
}

/// A picture of the forge by its name and its size in points.
macro_rules! forged {
    ($name:literal, $wide:expr, $high:expr) => {
        forged!($name, $wide, $high, Once)
    };
    ($name:literal, $wide:expr, $high:expr, $laid:ident) => {
        crate::forged::Forged {
            name: $name,
            png: include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/forged/",
                $name,
                ".png"
            )),
            size: [$wide, $high],
            laid: crate::forged::Laid::$laid,
        }
    };
}
pub(crate) use forged;

/// The name of a picture, its size in pixels and its theme.
type Key = (&'static str, [u32; 2], Palette);

/// The pictures that are ready, the last used at the end.
static READY: Mutex<Vec<(Key, Arc<[Pixels]>)>> = Mutex::new(Vec::new());

/// The bytes of ready pictures that are kept.
const KEPT: usize = 24 << 20;

impl Forged {
    /// The picture for a place `width` points wide. It is never made larger than it was drawn:
    /// the screen does that.
    fn picture(self, look: &Look, width: f32) -> Pixels {
        let size = self.pixels(look, width);
        let key = (self.name, size, look.theme.palette);
        let own = kept(key, || {
            let (size, bytes) = self.make(size, look.theme.palette)?;
            Some(vec![Pixels::from_rgba(size[0], size[1], bytes)])
        });
        own.first().cloned().unwrap_or_default()
    }

    /// How many pixels it has on the screen at that width.
    fn pixels(self, look: &Look, width: f32) -> [u32; 2] {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "at most a few thousand"
        )]
        let count = |points: f32| (points * look.pixels).round().clamp(1.0, 4096.0) as u32;
        [count(width), count(width * self.size[1] / self.size[0])]
    }

    /// A grey picture for a ground, in colours from the first of `shades` to the second. It
    /// has no fine lines, so it is drawn at its own size however large the window is.
    pub(crate) fn ground(self, look: &Look, shades: [Color; 2]) -> Pixels {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "about a thousand"
        )]
        self.shaded(look, shades, self.size.map(|own| own as u32))
    }

    /// The same for a place that is only `width` points wide.
    pub(crate) fn little_ground(self, look: &Look, shades: [Color; 2], width: f32) -> Pixels {
        self.shaded(look, shades, self.pixels(look, width))
    }

    fn shaded(self, look: &Look, shades: [Color; 2], size: [u32; 2]) -> Pixels {
        let own = kept((self.name, size, look.theme.palette), || {
            let own = decode_rgba8(self.png, DecodeLimits::default()).ok()?;
            let from = [own.info.width, own.info.height];
            let small = size[0] < from[0] && size[1] < from[1];
            let (size, mut bytes) = if small {
                (size, shrunk(&own.pixels, from, size))
            } else {
                (from, own.pixels)
            };
            shade(&mut bytes, shades);
            Some(vec![Pixels::from_rgba(size[0], size[1], bytes)])
        });
        own.first().cloned().unwrap_or_default()
    }

    /// The same in exactly `size` pixels, all of which it covers: what is too much of it, above and
    /// below or at the sides, is cut off. The caller keeps it.
    pub(crate) fn covering(self, shades: [Color; 2], size: [u32; 2]) -> Option<Pixels> {
        let own = decode_rgba8(self.png, DecodeLimits::default()).ok()?;
        let mut bytes = stretched(&own.pixels, [own.info.width, own.info.height], size);
        shade(&mut bytes, shades);
        Some(Pixels::from_rgba(size[0], size[1], bytes))
    }

    /// Its pixels, toned for a theme, and how many there are across and down.
    fn make(self, size: [u32; 2], palette: Palette) -> Option<([u32; 2], Vec<u8>)> {
        let own = decode_rgba8(self.png, DecodeLimits::default()).ok()?;
        let from = [own.info.width, own.info.height];
        let mut bytes = own.pixels;
        tone(&mut bytes, palette);
        let (from, bytes) = match self.laid {
            Laid::Once => (from, bytes),
            Laid::Across => ([from[0] * 2, from[1]], beside(&bytes, from[0])),
            Laid::Down => ([from[0], from[1] * 2], below(&bytes, from[0])),
        };
        let twice = |own: u32, laid: Laid| if self.laid == laid { own * 2 } else { own };
        let to = [twice(size[0], Laid::Across), twice(size[1], Laid::Down)];
        if to[0] >= from[0] || to[1] >= from[1] {
            return Some((from, bytes));
        }
        Some((to, shrunk(&bytes, from, to)))
    }

    /// The picture, `width` points wide.
    pub(crate) fn el(self, look: &Look, width: f32) -> El {
        let [wide, high] = self.size;
        rune::el()
            .size(width, width * high / wide)
            .pixels(&self.picture(look, width))
            .shrink_by(0.0)
            .inert()
            .a11y_hidden()
    }

    /// The picture at its own size.
    pub(crate) fn whole(self, look: &Look) -> El {
        self.el(look, self.size[0])
    }

    /// The picture over and over, beside its mirror image, in all the room there is.
    pub(crate) fn tiled(self, look: &Look) -> El {
        self.tiled_at(look, 1.0)
    }

    /// The same, at `scale` times its own size.
    pub(crate) fn tiled_at(self, look: &Look, scale: f32) -> El {
        let [wide, high] = self.size.map(|own| own * scale);
        let tile = match self.laid {
            Laid::Once => [wide, high],
            Laid::Across => [wide * 2.0, high],
            Laid::Down => [wide, high * 2.0],
        };
        over_all(rune::el())
            .pixels_tile(&self.picture(look, wide), tile)
            .inert()
            .a11y_hidden()
    }
}

/// Gives grey pixels their colours, from the first of `shades` to the second.
fn shade(bytes: &mut [u8], [dark, light]: [Color; 2]) {
    let shades: Vec<[u8; 3]> = (0..=255_u8)
        .map(|step| rgb(dark.mix(light, f32::from(step) / 255.0)))
        .collect();
    for pixel in bytes.as_chunks_mut::<4>().0 {
        let shade = shades.get(usize::from(pixel[0]));
        for (own, new) in pixel.iter_mut().zip(shade.into_iter().flatten()) {
            *own = *new;
        }
    }
}

/// Where the pixels of a line of `to` lie on one of `from`, each of which is `step` long: the
/// place before it, and how much of the one after it is seen, of 256.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "a few thousand pixels"
)]
fn places(from: u32, to: u32, step: f32) -> impl Iterator<Item = (usize, u32)> {
    let first = (from as f32 - to as f32 * step) * 0.5;
    (0..to).map(move |own| {
        let at = (first + (own as f32 + 0.5) * step - 0.5).clamp(0.0, (from - 1) as f32);
        (at as usize, (at.fract() * 256.0) as u32)
    })
}

/// The middle of a grey picture, stretched evenly over `to` pixels as a screen would do it.
#[expect(clippy::cast_precision_loss, reason = "a few thousand pixels")]
fn stretched(bytes: &[u8], from: [u32; 2], to: [u32; 2]) -> Vec<u8> {
    let step = (from[0] as f32 / to[0] as f32).min(from[1] as f32 / to[1] as f32);
    let pixels = bytes.as_chunks::<4>().0;
    let across: Vec<_> = places(from[0], to[0], step).collect();
    let mix = |one: u32, two: u32, share: u32| one * (256 - share) + two * share;
    let mut own = Vec::with_capacity(weight(to));
    for (line, below) in places(from[1], to[1], step) {
        let line = |more: usize| {
            let start = (line + more).min(from[1] as usize - 1) * from[0] as usize;
            pixels
                .get(start..start + from[0] as usize)
                .unwrap_or_default()
        };
        let [upper, lower] = [line(0), line(1)];
        let grey = |line: &[[u8; 4]], at: usize| {
            let own = line.get(at).or(line.last());
            own.map_or(0, |own| u32::from(own[0]))
        };
        for (at, right) in &across {
            let [upper, lower] =
                [upper, lower].map(|line| mix(grey(line, *at), grey(line, at + 1), *right));
            let own_grey = (mix(upper, lower, below) + (1 << 15)) >> 16;
            #[expect(clippy::cast_possible_truncation, reason = "a mean of bytes")]
            own.extend([own_grey as u8, own_grey as u8, own_grey as u8, 255]);
        }
    }
    own
}

/// A picture of `size` pixels in which `color` tells the colour at a place, from 0 to 1 along and
/// down.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "a few hundred pixels, and shades from 0 to 255"
)]
pub(crate) fn painted(
    name: &'static str,
    look: &Look,
    size: [f32; 2],
    color: impl Fn([f32; 2]) -> Color,
) -> Pixels {
    let [wide, high] = size.map(|own| (own.round() as u32).max(1));
    let own = kept((name, [wide, high], look.theme.palette), || {
        let middle = |at: u32, of: u32| (at as f32 + 0.5) / of as f32;
        let places = (0..high).flat_map(|y| (0..wide).map(move |x| (x, y)));
        let bytes = places.flat_map(|(x, y)| {
            let own = color([middle(x, wide), middle(y, high)]);
            let [red, green, blue] = rgb(own);
            [
                red,
                green,
                blue,
                (own.a.clamp(0.0, 1.0) * 255.0).round() as u8,
            ]
        });
        Some(vec![Pixels::from_rgba(wide, high, bytes.collect())])
    });
    own.first().cloned().unwrap_or_default()
}

/// The value at `at`, on straight lines between `stops`, which are in order.
pub(crate) fn between(stops: &[(f32, f32)], at: f32) -> f32 {
    let mut last: Option<(f32, f32)> = None;
    for (place, value) in stops.iter().copied() {
        if at <= place {
            return last.map_or(value, |(from, first)| {
                let share = (at - from) / (place - from).max(f32::EPSILON);
                first + (value - first) * share
            });
        }
        last = Some((place, value));
    }
    last.map_or(0.0, |(_, value)| value)
}

/// The pictures that are kept under `key`, or new ones.
fn kept(key: Key, make: impl FnOnce() -> Option<Vec<Pixels>>) -> Arc<[Pixels]> {
    let mut ready = READY.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(at) = ready.iter().position(|(own, _)| *own == key) {
        let own = ready.remove(at);
        let pictures = Arc::clone(&own.1);
        ready.push(own);
        return pictures;
    }
    let pictures: Arc<[Pixels]> = make().unwrap_or_default().into();
    ready.push((key, Arc::clone(&pictures)));
    let weigh = |pictures: &[Pixels]| -> usize {
        let sizes = pictures.iter().map(Pixels::size);
        sizes.map(|(wide, high)| weight([wide, high])).sum()
    };
    let mut whole: usize = ready.iter().map(|(_, own)| weigh(own)).sum();
    while whole > KEPT && ready.len() > 1 {
        let (_, old) = ready.remove(0);
        whole -= weigh(&old);
    }
    pictures
}

/// A colour as it is written in a picture.
fn rgb(color: Color) -> [u8; 3] {
    [color.r, color.g, color.b].map(|own| {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "from 0 to 255"
        )]
        let byte = (extended_srgb_encode(own).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        byte
    })
}

fn weight([wide, high]: [u32; 2]) -> usize {
    wide as usize * high as usize * 4
}

/// A picture that is cut at its corners. They stay as they are, and what lies between them is
/// repeated beside its mirror image, so that it fits around anything.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Cut {
    pub(crate) whole: Forged,
    /// How far a corner reaches in, in points.
    pub(crate) corner: [f32; 2],
    /// What lies in the middle belongs to it. Else it is only a rim.
    pub(crate) filled: bool,
}

impl Cut {
    /// The picture around everything that it is put in, with its corners at `scale` times their
    /// size. What it is put in has to be at least as large as two corners.
    pub(crate) fn around(self, look: &Look, scale: f32) -> El {
        let size = self.whole.pixels(look, self.whole.size[0] * scale);
        let parts = kept((self.whole.name, size, look.theme.palette), || {
            self.parts(size, look)
        });
        let [left, top] = self.corners(size);
        // Everything ends on a pixel of the screen, or light would show between two parts.
        #[expect(clippy::cast_precision_loss, reason = "at most a few hundred")]
        let points = |pixels: u32| pixels as f32 / look.pixels;
        let across = points((size[0] - left * 2) * 2);
        let down = points((size[1] - top * 2) * 2);
        let [left, top] = [points(left), points(top)];
        let mut own = over_all(rune::el()).inert().a11y_hidden();
        for (index, picture) in parts.iter().enumerate() {
            let (column, row) = (index % 3, index / 3);
            let middle = column == 1 && row == 1;
            if (middle && !self.filled)
                || (column == 1 && across <= 0.0)
                || (row == 1 && down <= 0.0)
            {
                continue;
            }
            // From which sides it is held, and how large a tile of it is.
            let (from_left, from_right, wide, tile_wide) = match column {
                0 => (Some(0.0), None, Some(left), left * 2.0),
                1 => (Some(left), Some(left), None, across),
                _ => (None, Some(0.0), Some(left), left * 2.0),
            };
            let (from_top, from_bottom, high, tile_high) = match row {
                0 => (Some(0.0), None, Some(top), top * 2.0),
                1 => (Some(top), Some(top), None, down),
                _ => (None, Some(0.0), Some(top), top * 2.0),
            };
            let part = rune::el().pin(from_left, from_top, from_right, from_bottom);
            let mut part = if column == 1 || row == 1 {
                part.pixels_tile(picture, [tile_wide, tile_high])
            } else {
                part.pixels(picture)
            };
            if let Some(wide) = wide {
                part = part.w(wide);
            }
            if let Some(high) = high {
                part = part.h(high);
            }
            own = own.child(part);
        }
        own
    }

    /// How many pixels a corner takes across and down in a picture of that size.
    fn corners(self, size: [u32; 2]) -> [u32; 2] {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss,
            reason = "at most a few hundred"
        )]
        let corner = |own: f32, of: f32, pixels: u32| {
            ((own / of * pixels as f32).round() as u32).clamp(1, (pixels / 2).max(1))
        };
        let ([wide, high], [across, down]) = (self.whole.size, self.corner);
        [corner(across, wide, size[0]), corner(down, high, size[1])]
    }

    /// Its nine parts, row by row. What repeats has its mirror image beside it and below it, also
    /// where it repeats only one way: at its border the screen mixes a tile with the next one, and
    /// that has to look the same.
    fn parts(self, size: [u32; 2], look: &Look) -> Option<Vec<Pixels>> {
        let ([wide, high], bytes) = self.whole.make(size, look.theme.palette)?;
        let [left, top] = self.corners([wide, high]);
        let columns = [(0, left), (left, wide - left), (wide - left, wide)];
        let rows = [(0, top), (top, high - top), (high - top, high)];
        let mut parts = Vec::with_capacity(9);
        for (row, (above, below_)) in rows.into_iter().enumerate() {
            for (column, (from, until)) in columns.into_iter().enumerate() {
                let mut part = Vec::new();
                let lines = bytes.chunks_exact(wide as usize * 4);
                for line in lines.skip(above as usize).take((below_ - above) as usize) {
                    part.extend_from_slice(line.get(from as usize * 4..until as usize * 4)?);
                }
                let mut size = [until - from, below_ - above];
                if size[0] == 0 || size[1] == 0 {
                    parts.push(Pixels::new());
                    continue;
                }
                if column == 1 || row == 1 {
                    part = beside(&part, size[0]);
                    part = below(&part, size[0] * 2);
                    size = size.map(|own| own * 2);
                }
                parts.push(Pixels::from_rgba(size[0], size[1], part));
            }
        }
        Some(parts)
    }
}

/// Every row, and after it the same row backwards.
fn beside(bytes: &[u8], wide: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len() * 2);
    for row in bytes.chunks_exact(wide as usize * 4) {
        out.extend_from_slice(row);
        out.extend(row.rchunks_exact(4).flatten());
    }
    out
}

/// All rows, and after them the same rows from the last to the first.
fn below(bytes: &[u8], wide: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len() * 2);
    out.extend_from_slice(bytes);
    out.extend(bytes.rchunks_exact(wide as usize * 4).flatten());
    out
}

/// A smaller picture. Every new pixel is the mean of what lies under it, weighed by how much of it
/// is covered and how solid it is.
fn shrunk(bytes: &[u8], from: [u32; 2], to: [u32; 2]) -> Vec<u8> {
    let across = shares(from[0], to[0]);
    let down = shares(from[1], to[1]);
    let row_bytes = from[0] as usize * 4;
    let mut out = Vec::with_capacity(weight(to));
    let mut rows = vec![[0.0_f32; 4]; to[0] as usize];
    for (first, weights) in &down {
        rows.fill([0.0; 4]);
        for (row, down) in bytes.chunks_exact(row_bytes).skip(*first).zip(weights) {
            for (sum, (first, weights)) in rows.iter_mut().zip(&across) {
                let pixels = row.as_chunks::<4>().0;
                for ([red, green, blue, alpha], across) in pixels.iter().skip(*first).zip(weights) {
                    let solid = f32::from(*alpha) * across * down;
                    let own = [red, green, blue].map(|own| f32::from(*own) * solid);
                    for (sum, own) in sum.iter_mut().zip([own[0], own[1], own[2], solid]) {
                        *sum += own;
                    }
                }
            }
        }
        for [red, green, blue, alpha] in &rows {
            let solid = alpha.max(f32::EPSILON);
            for own in [red / solid, green / solid, blue / solid, *alpha] {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "from 0 to 255"
                )]
                out.push((own + 0.5) as u8);
            }
        }
    }
    out
}

/// For every new pixel along one side: the first old one under it, and how much of each it covers.
/// All shares of one come to 1.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a side has a few thousand pixels"
)]
fn shares(from: u32, to: u32) -> Vec<(usize, Vec<f32>)> {
    let step = from as f32 / to as f32;
    (0..to)
        .map(|own| {
            let (start, end) = (
                own as f32 * step,
                ((own + 1) as f32 * step).min(from as f32),
            );
            let first = start.floor() as usize;
            let covered = (first..(end.ceil() as usize).max(first + 1))
                .map(|old| (end.min(old as f32 + 1.0) - start.max(old as f32)).max(0.0) / step)
                .collect();
            (first, covered)
        })
        .collect()
}

/// How a theme changes what was rendered. Every pixel is taken for iron, for worn edges or for
/// blood by its colour, and each of these gets a tint of its own, from 0 to more than 1.
struct Tone {
    iron: [f32; 3],
    edge: [f32; 3],
    /// Where the red goes: the share of its light in each channel.
    blood: [f32; 3],
}

fn tone_of(palette: Palette) -> Option<Tone> {
    match palette {
        // The pieces are rendered as this theme wants them.
        Palette::Sanguine | Palette::Daywalker => None,
        Palette::Nosferatu => Some(Tone {
            iron: [0.92, 1.0, 0.95],
            edge: [1.12, 1.14, 1.02],
            blood: [0.92, 0.02, 0.03],
        }),
        Palette::Carmilla => Some(Tone {
            iron: [1.04, 0.90, 0.98],
            edge: [1.34, 1.04, 0.86],
            blood: [0.88, 0.02, 0.12],
        }),
        Palette::MidnightMass => Some(Tone {
            iron: [0.82, 0.95, 1.20],
            edge: [1.36, 1.10, 0.60],
            blood: [1.0, 0.04, 0.05],
        }),
        Palette::Olympus => Some(Tone {
            iron: [1.10, 0.86, 0.66],
            edge: [1.46, 1.08, 0.52],
            blood: [1.0, 0.12, 0.02],
        }),
    }
}

fn tone(bytes: &mut [u8], palette: Palette) {
    let Some(tone) = tone_of(palette) else { return };
    for [red, green, blue, _] in bytes.as_chunks_mut::<4>().0 {
        let [r, g, b] = [*red, *green, *blue].map(|own| f32::from(own) / 255.0);
        let most = r.max(g).max(b).max(1.0 / 255.0);
        let warm = (r - b) / most;
        let bloody = (((r - g) / most - 0.42) / 0.3).clamp(0.0, 1.0);
        let worn = ((warm - 0.12) / 0.3).clamp(0.0, 1.0);
        let grey = r * 0.3 + g * 0.59 + b * 0.11;
        let own = |iron: f32, edge: f32, blood: f32, old: f32| {
            let metal = grey * (iron + (edge - iron) * worn);
            // What is grey in the red is light on it, and stays.
            let red = g.min(b) + (r - g.min(b)) * blood;
            let new = metal + (red - metal) * bloody;
            // Half of what it was, so that the pieces keep their own life.
            (new * 0.8 + old * 0.2 * (1.0 - bloody) + new * 0.2 * bloody).clamp(0.0, 1.0)
        };
        let [ir, ig, ib] = tone.iron;
        let [er, eg, eb] = tone.edge;
        let [br, bg, bb] = tone.blood;
        let new = [own(ir, er, br, r), own(ig, eg, bg, g), own(ib, eb, bb, b)];
        for (channel, own) in [red, green, blue].into_iter().zip(new) {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "from 0 to 255"
            )]
            let byte = (own * 255.0 + 0.5) as u8;
            *channel = byte;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_smaller_picture_keeps_its_light_and_its_edges() {
        // Black and white in turn is grey when it is half as large, and what is clear has no say
        // in the colour.
        let row = [
            [0, 0, 0, 255],
            [255, 255, 255, 255],
            [200, 10, 10, 255],
            [0, 0, 0, 0],
        ];
        let bytes: Vec<u8> = [row, row].concat().concat();
        assert_eq!(
            shrunk(&bytes, [4, 2], [2, 1]),
            [128, 128, 128, 255, 200, 10, 10, 128]
        );
    }

    #[test]
    fn a_stretched_picture_covers_all_and_keeps_its_middle() {
        let grey = |own: u8| [own, own, own, 255];
        let row = [0, 100, 200, 100].map(grey);
        let bytes: Vec<u8> = [row, row].concat().concat();
        // As it is, it is a copy.
        assert_eq!(stretched(&bytes, [4, 2], [4, 2]), bytes);
        // Of what is too wide the sides are cut off, evenly.
        let middle = [100, 200].map(grey);
        assert_eq!(
            stretched(&bytes, [4, 2], [2, 2]),
            [middle, middle].concat().concat()
        );
        let large = stretched(&bytes, [4, 2], [9, 5]);
        assert_eq!(large.len(), weight([9, 5]));
        assert!(large.as_chunks::<4>().0.iter().all(|own| own[3] == 255));
    }

    #[test]
    fn every_old_pixel_counts_once() {
        for (from, to) in [(7, 3), (480, 361), (100, 99), (64, 32), (5, 1)] {
            let all = shares(from, to);
            for (_, own) in &all {
                assert!(
                    (own.iter().sum::<f32>() - 1.0).abs() < 1e-3,
                    "{from} to {to}"
                );
            }
            let last = all.last().map(|(first, own)| first + own.len());
            assert!(last.is_some_and(|last| last >= from as usize && last <= from as usize + 1));
        }
    }

    #[test]
    fn a_value_lies_on_the_line_between_its_stops() {
        let stops = [(0.2, 1.0), (0.6, 3.0)];
        let found = [0.0, 0.2, 0.4, 0.6, 1.0].map(|at| between(&stops, at));
        for (found, wanted) in found.into_iter().zip([1.0, 1.0, 2.0, 3.0, 3.0]) {
            assert!((found - wanted).abs() < 1e-5, "{found}, not {wanted}");
        }
    }

    #[test]
    fn a_mirror_image_meets_itself() {
        let bytes: Vec<u8> = (0..16).collect();
        let wide = beside(&bytes, 2);
        assert_eq!(wide.get(4..8), wide.get(8..12));
        let high = below(&bytes, 2);
        assert_eq!(high.get(8..16), high.get(16..24));
    }
}
