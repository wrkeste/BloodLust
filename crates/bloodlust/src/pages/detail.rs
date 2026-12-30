//! The panel about one download: its rose window, its facts, and what happened to it.

use bloodlust_art::widgets::{
    Button, afloat, below, beside, crested, fact_of, heading, line, scrolling, uncut, words,
};
use bloodlust_art::{Breadth, Heart, Look, Palette, Sign, medallion, rose, space, type_};
use bloodlust_link::protocol::{Download, Status};
use rune::{Align, El, LocalTime};

use crate::app::State;
use crate::figures;
use crate::keys::{Command, caps};
use crate::moves::Word;
use crate::words::status;

/// The panel at the side of a list, where there is room for it and a person wants it.
pub(super) fn at_side(state: &State, look: &Look) -> Option<El> {
    let download = state.watched()?;
    let there = is_beside(state, look);
    there.then(|| {
        let panel = panel(state, look, download).key("detail/beside");
        look.motion.slide(panel, space::HALL, 0.0)
    })
}

/// The panel over the page, where there is no room beside the list. A press beside it closes it.
pub(crate) fn over(state: &State, look: &Look) -> Option<El> {
    let download = state.watched()?;
    if is_wide(look) || !is_shown(state, look) {
        return None;
    }
    let stone = over_all().inert().fill(look.theme.vault);
    let panel = rune::el()
        .key("detail/over")
        .h_full()
        .max_w(look.width)
        .role("dialog")
        .label("Details")
        .modal(true, |state: &mut State| state.show_details(false))
        .child(stone)
        .child(panel(state, look, download));
    let panel = look.motion.slide(panel, space::HALL, 0.0);
    Some(afloat("detail/float", panel).justify_end())
}

fn over_all() -> El {
    rune::row().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
}

fn is_wide(look: &Look) -> bool {
    look.breadth() == Breadth::Wide
}

/// Nothing is there until one is chosen.
pub(super) fn is_beside(state: &State, look: &Look) -> bool {
    is_wide(look) && is_shown(state, look)
}

/// Whether the panel is on the screen, beside the list or over it.
pub(crate) fn is_shown(state: &State, look: &Look) -> bool {
    let settings = state.core.settings.as_ref();
    let open = if is_wide(look) {
        settings.is_some_and(|settings| settings.look.detail)
    } else {
        state.details
    };
    open && state.watched().is_some()
}

impl State {
    /// Beside the list the panel stays for good. Over it, it is there until it is closed.
    pub(crate) fn show_details(&mut self, show: bool) {
        if is_wide(&self.look()) {
            self.change(|settings| settings.look.detail = show);
        } else {
            self.details = show;
        }
    }
}

fn panel(state: &State, look: &Look, download: &Download) -> El {
    let ground = rune::col()
        .key("detail")
        .w_full()
        .h_full()
        .padding(space::PANEL);
    let panel = crested(look, ground).child(about(state, look, download));
    rune::el()
        .w(space::DETAIL)
        .h_full()
        .shrink_by(0.0)
        .py(space::SNUG)
        .child(panel)
}

fn about(state: &State, look: &Look, download: &Download) -> El {
    let theme = &look.theme;
    let own = state.moves.of(download, state.units());
    let close = Button::sign(look, "detail/close", Sign::Close, "Close the details")
        .keys(caps(Command::Details))
        .on_press(|state: &mut State| state.show_details(false));
    let head = beside(space::SNUG)
        .w_full()
        .items_start()
        .child(
            words(&*download.name, type_::NAME, theme.title)
                .max_lines(2)
                .help_when_truncated(&*download.name)
                .grow(1.0)
                .pt(space::SNUG),
        )
        .child(close);
    let room = space::DETAIL - 2.0 * space::PANEL;
    // Olympus shows how much is there as blood in a medallion, the others as a rose window.
    let olympus = state
        .core
        .settings
        .as_ref()
        .is_some_and(|settings| settings.look.theme == Palette::Olympus.key());
    let window = if olympus {
        let heart = Heart {
            level: &own.share,
            pace: &state.moves.flow.pace,
            tide: &state.moves.tide,
            alive: download.status == Status::Running,
        };
        medallion(
            look,
            "detail/medallion",
            "How much of the file is there",
            heart,
            space::ROSE.min(room),
        )
    } else {
        rose(
            look,
            "detail/rose",
            "Which parts of the file are there",
            &state.moves.slices,
            space::ROSE.min(room),
        )
    };
    let share = own.percent.told(uncut("", type_::NUMBER, theme.title));
    let share = over_all().instant_changes().center().inert().child(share);
    let window = rune::row()
        .w_full()
        .justify_center()
        .child(rune::el().child(window).child(share));

    let told = |name, text: &str| {
        let value = line(text, type_::BODY, theme.ink).align(Align::End);
        fact_of(look, name, value.help_when_truncated(text)).key(format!("detail/{name}"))
    };
    let live = |name, word: &Word| {
        let value = word.told(uncut("", type_::BODY, theme.ink));
        let value = value.instant_changes();
        fact_of(look, name, value).key(format!("detail/{name}"))
    };
    let runs = download.status == Status::Running;
    let facts = below(0.0)
        .child(told("Status", status(download)))
        .child(live("Size", &own.amount))
        .children(runs.then(|| live("Speed", &own.speed)))
        .children(runs.then(|| live("Time", &own.left)))
        .child(told("Folder", &download.folder))
        .child(told("Link", &download.url));

    let detail = state
        .core
        .detail
        .iter()
        .filter(|detail| detail.id == download.id);
    let log = detail
        .flat_map(|detail| detail.log.iter().enumerate().rev())
        .map(|(nth, said)| {
            let at = LocalTime::at(said.at);
            beside(space::GAP)
                .key(nth.to_string())
                .w_full()
                .items_start()
                .child(uncut(
                    figures::clock(at.hour * 60 + at.minute),
                    type_::SECOND,
                    theme.ink_faint,
                ))
                .child(
                    words(&*said.text, type_::SECOND, theme.ink_soft)
                        .grow(1.0)
                        .shrink(),
                )
        });
    let inside = below(space::WIDE)
        .child(window)
        .child(heading(look, "Facts"))
        .child(facts)
        .child(heading(look, "What happened"))
        .child(below(space::TIGHT).children(log));
    below(space::GAP)
        .h_full()
        .child(head)
        .child(scrolling(inside.key("detail/scroll")).grow(1.0))
}
