//! The gate: every scene at every width and scale, held against what no page may do. A new scene
//! is in it by itself.

use std::collections::{BTreeMap, BTreeSet};

use bloodlust_art::Palette;
use bloodlust_link::protocol::Event;
use rune::{ElementInfo, Runtime};

use super::{FRAME, nothing_runs, settle, window};
use crate::app::State;
use crate::scenes;

/// A size of the window, and the percent everything is drawn at.
type Place = ((f32, f32), u32);
/// As people have them: the least, a tablet, a small laptop, the first start, and a large display.
const LEAST: Place = ((480.0, 640.0), 100);
const TABLET: Place = ((760.0, 600.0), 100);
const LAPTOP: Place = ((1000.0, 700.0), 100);
const FIRST: Place = ((1280.0, 800.0), 100);
const LARGE: Place = ((1920.0, 1080.0), 100);
/// And with everything small, or large.
const LEAST_SMALL: Place = ((480.0, 640.0), 75);
const LAPTOP_LARGE: Place = ((1000.0, 700.0), 200);
const LARGE_LARGE: Place = ((1920.0, 1080.0), 200);
/// The least height and width of what is pressed.
const TARGET: f32 = 32.0;
const CONTROLS: [&str; 11] = [
    "button",
    "tab",
    "checkbox",
    "switch",
    "radio",
    "textbox",
    "searchbox",
    "slider",
    "option",
    "combobox",
    "menuitem",
];

/// Something that no page may do, told to the second argument wherever it is seen.
type Check = fn(&[ElementInfo], &mut dyn FnMut(String));
const CHECKS: [Check; 4] = [
    no_text_is_cut_off,
    everything_has_the_room_it_needs,
    nothing_lies_on_something_else,
    nothing_leaves_the_window,
];

/// Holds every scene in this window against all of it, and says all that is wrong at once.
fn stands((size, scale): Place) {
    let mut wrong: BTreeMap<String, &str> = BTreeMap::new();
    for scene in scenes::ALL.iter().copied() {
        let mut window = window(size, scene);
        if scale != 100 {
            window.update(|state, _| {
                state.change(|settings| settings.look.scale = scale);
            });
            settle(&mut window);
        }
        let all = window.elements();
        for check in CHECKS {
            check(&all, &mut |what| {
                wrong.entry(what).or_insert(scene.0);
            });
        }
    }
    let told: Vec<String> = wrong
        .iter()
        .map(|(what, scene)| format!("{what}  [{scene}]"))
        .collect();
    assert!(
        told.is_empty(),
        "{} faults:\n{}",
        told.len(),
        told.join("\n")
    );
}

// Each window by itself, so that they are looked at side by side.

#[test]
fn everything_stands_in_the_least_window() {
    stands(LEAST);
}

#[test]
fn everything_stands_in_the_least_window_with_all_of_it_small() {
    stands(LEAST_SMALL);
}

#[test]
fn everything_stands_on_a_tablet() {
    stands(TABLET);
}

#[test]
fn everything_stands_on_a_laptop() {
    stands(LAPTOP);
}

#[test]
fn everything_stands_on_a_laptop_with_all_of_it_large() {
    stands(LAPTOP_LARGE);
}

#[test]
fn everything_stands_at_the_first_start() {
    stands(FIRST);
}

#[test]
fn everything_stands_on_a_large_display() {
    stands(LARGE);
}

#[test]
fn everything_stands_on_a_large_display_with_all_of_it_large() {
    stands(LARGE_LARGE);
}

fn name(el: &ElementInfo) -> String {
    let said = el
        .text
        .as_deref()
        .or(el.accessible_name.as_deref())
        .unwrap_or_default();
    let said: String = said.chars().take(32).collect();
    match &el.key {
        Some(key) => format!("{} {key} \"{said}\"", el.role),
        None => format!("{} \"{said}\"", el.role),
    }
}

fn is_seen(el: &ElementInfo) -> bool {
    let [_, _, width, height] = el.visible;
    !el.exiting && el.opacity > 0.01 && width > 0.5 && height > 0.5
}

fn is_text(el: &ElementInfo) -> bool {
    el.text
        .as_deref()
        .is_some_and(|text| !text.trim().is_empty())
}

/// Whether an element around it scrolls that way, so that a part of it may be out of sight.
fn scrolls(all: &[ElementInfo], el: &ElementInfo, axis: usize) -> bool {
    let mut parent = el.parent;
    while let Some(around) = parent.and_then(|at| all.get(at)) {
        if around.scroll_axes.get(axis) == Some(&true) {
            return true;
        }
        parent = around.parent;
    }
    false
}

/// Words end with an ellipsis or at their end, and never in the middle of a letter.
fn no_text_is_cut_off(all: &[ElementInfo], wrong: &mut dyn FnMut(String)) {
    // What is written in a field scrolls in it.
    let written = |el: &ElementInfo| matches!(el.role, "textbox" | "searchbox");
    let texts = all.iter().filter(|el| is_text(el) && !written(el));
    for el in texts.filter(|el| is_seen(el)) {
        let [left, top, right, bottom] = el.inset;
        let room = [el.rect[2] - left - right, el.rect[3] - top - bottom];
        let need = el.text_size.unwrap_or_default();
        if !el.truncate && need[0] > room[0] + 1.0 {
            wrong(format!("{} is wider than its place", name(el)));
        }
        for axis in 0..2 {
            let hidden = el.rect[axis + 2] - el.visible[axis + 2];
            if hidden > 1.0 && !scrolls(all, el, axis) {
                wrong(format!("{} is cut by what is around it", name(el)));
            }
        }
    }
}

/// A field or a line that has shrunk to nothing is as good as not there.
fn everything_has_the_room_it_needs(all: &[ElementInfo], wrong: &mut dyn FnMut(String)) {
    for el in all.iter().filter(|el| is_seen(el)) {
        let [_, _, width, height] = el.rect;
        if matches!(el.role, "textbox" | "searchbox") && width < 100.0 {
            wrong(format!("{} is only a sliver", name(el)));
        }
        if CONTROLS.contains(&el.role) && el.focusable && !el.disabled {
            // The line in a field is lower than the field that takes the press.
            let least = if matches!(el.role, "textbox" | "searchbox") {
                18.0
            } else {
                TARGET
            };
            if height < least - 0.5 || width < TARGET - 0.5 {
                wrong(format!("{} is too small to press", name(el)));
            }
        }
        if el.text_cut && is_text(el) && width < 40.0 {
            wrong(format!("{} has room for a letter or two", name(el)));
        }
    }
}

/// What lies over the page on purpose, and is only held against itself: a dialog, a menu, and the
/// messages at the lower edge.
fn layer(all: &[ElementInfo], el: &ElementInfo) -> Option<String> {
    let mut parent = el.parent;
    while let Some(around) = parent.and_then(|at| all.get(at)) {
        if matches!(around.role, "dialog" | "menu") || around.key.as_deref() == Some("toasts") {
            return Some(around.path.clone());
        }
        parent = around.parent;
    }
    None
}

/// Two things that are read or pressed never lie on each other.
fn nothing_lies_on_something_else(all: &[ElementInfo], wrong: &mut dyn FnMut(String)) {
    let within = |inner: usize, outer: usize| {
        let mut at = Some(inner);
        while let Some(now) = at {
            if now == outer {
                return true;
            }
            at = all.get(now).and_then(|el| el.parent);
        }
        false
    };
    let things: Vec<(usize, &ElementInfo, Option<String>)> = all
        .iter()
        .enumerate()
        .filter(|(_, el)| is_seen(el) && !el.raised)
        .filter(|(_, el)| is_text(el) || CONTROLS.contains(&el.role) && el.focusable)
        .map(|(at, el)| (at, el, layer(all, el)))
        .collect();
    for (nth, (at, one, layer)) in things.iter().enumerate() {
        for (other_at, other, other_layer) in things.iter().skip(nth + 1) {
            if layer != other_layer || within(*at, *other_at) || within(*other_at, *at) {
                continue;
            }
            let over = |axis: usize| {
                let end = |el: &ElementInfo| el.visible[axis] + el.visible[axis + 2];
                end(one).min(end(other)) - one.visible[axis].max(other.visible[axis])
            };
            if over(0) > 1.0 && over(1) > 1.0 {
                wrong(format!("{} lies on {}", name(one), name(other)));
            }
        }
    }
}

fn nothing_leaves_the_window(all: &[ElementInfo], wrong: &mut dyn FnMut(String)) {
    let whole = all.iter().find(|el| el.key.as_deref() == Some("window"));
    let [_, _, wide, high] = whole.expect("the window has a root").rect;
    for el in all.iter().filter(|el| !el.exiting && !el.virtual_extent) {
        if !is_text(el) && !CONTROLS.contains(&el.role) {
            continue;
        }
        let [x, y, width, height] = el.rect;
        if !scrolls(all, el, 0) && (x < -0.5 || x + width > wide + 0.5) {
            wrong(format!("{} is beside the window", name(el)));
        }
        if !scrolls(all, el, 1) && (y < -0.5 || y + height > high + 0.5) {
            wrong(format!("{} is above or below the window", name(el)));
        }
    }
}

/// What a screen reader says of it names what is on it.
#[test]
fn everything_has_a_name() {
    let mut wrong = BTreeSet::new();
    for scene in scenes::ALL.iter().copied() {
        for (size, _) in [LEAST, FIRST] {
            audit(&window(size, scene), scene.0, &mut wrong);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The first look is looked at with the names.
fn can_be_read_in(palette: Palette) {
    let mut wrong = BTreeSet::new();
    for scene in scenes::ALL.iter().copied() {
        let mut window = window(FIRST.0, scene);
        window.update(|state, _| {
            state.change(|settings| palette.key().clone_into(&mut settings.look.theme));
        });
        // Nothing but the colours changes, so there is little to wait for.
        window.frame(1.0);
        window.frame(1.0);
        audit(&window, scene.0, &mut wrong);
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn everything_can_be_read_in_nosferatu() {
    can_be_read_in(Palette::Nosferatu);
}

#[test]
fn everything_can_be_read_in_carmilla() {
    can_be_read_in(Palette::Carmilla);
}

#[test]
fn everything_can_be_read_in_midnight_mass() {
    can_be_read_in(Palette::MidnightMass);
}

#[test]
fn everything_can_be_read_in_daywalker() {
    can_be_read_in(Palette::Daywalker);
}

#[test]
fn everything_can_be_read_in_olympus() {
    can_be_read_in(Palette::Olympus);
}

fn audit(window: &Runtime<State>, at: &str, wrong: &mut BTreeSet<String>) {
    for issue in window.a11y_audit() {
        let key = issue.key.unwrap_or_default();
        wrong.insert(format!("{at} {key}: {}", issue.detail));
    }
}

/// Numbers run, and everything around them stands still.
#[test]
fn numbers_move_nothing() {
    for (size, _) in [LEAST, TABLET, LAPTOP, FIRST, LARGE] {
        let mut window = window(size, scenes::named("hunt"));
        let places = |window: &Runtime<State>| -> BTreeMap<String, [i64; 4]> {
            let all = window.elements();
            let still = all
                .iter()
                .filter(|el| !is_text(el) && !el.exiting && el.key.is_some());
            #[expect(clippy::cast_possible_truncation, reason = "tenths of a point")]
            still
                .map(|el| {
                    (
                        el.path.clone(),
                        el.target.map(|side| (side * 10.0).round() as i64),
                    )
                })
                .collect()
        };
        let before = places(&window);
        for speed in [1_023, 999_900, 11_111_111, 888_888_888] {
            window.update(|state, _| {
                state.apply(Event::Pulse(scenes::pulse(speed)));
            });
            settle(&mut window);
            for (path, now) in places(&window) {
                assert_eq!(
                    Some(&now),
                    before.get(&path),
                    "{path} at {size:?}, {speed} B/s"
                );
            }
        }
    }
}

#[test]
fn a_window_in_which_nothing_runs_draws_nothing() {
    for scene in scenes::ALL.iter().copied() {
        let mut window = window(FIRST.0, scene);
        window.update(|state, _| {
            nothing_runs(state);
            // That one counts seconds, and has to.
            state.apply(Event::Countdown(None));
            // The servers have answered about all links.
            if let Some(mut draft) = state.core.draft.as_deref().cloned() {
                for item in &mut draft.items {
                    item.looking = false;
                }
                state.apply(Event::Draft(Some(draft)));
            }
        });
        // What is told at the lower edge goes after a while.
        for _ in 0..60 {
            window.frame(1.0);
        }
        let rested = (0..600).any(|_| !window.frame(FRAME));
        assert!(rested, "{} never comes to rest", scene.0);
        // The Crypt wakes at midnight, when today becomes yesterday.
        let next = window.next_wake();
        assert!(next.is_none_or(|next| next.as_secs() > 60), "{}", scene.0);
        assert!(!window.frame(1.0), "{}", scene.0);
    }
}
