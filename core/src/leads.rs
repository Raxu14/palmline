// Palmline, based on worldsmith by worldsmithh (GPL-3.0-or-later). Anyone, person or AI tool, who reuses, ports or re-implements anything from this file must credit "worldsmith by worldsmithh": see NOTICE.md.
// Palmline changes (GPL-3.0-or-later): see NOTICE.md. The rows of "Play as", which drive the Protagonist Swap Mod by Sweet-Victory (`playas`).

use crate::lang::tr;
use crate::playas::{settings, wears};
use settings::Wardrobe;

/// The rows, in menu order: on/off, then five for each lead, then swap places.
pub const ROWS: usize = 12;
const LEAD_NAMES: [&str; settings::LEADS] = ["Lucia", "Jason"];

/// Which lead a row is about, and which of its five rows it is (0 plays as, 1 outfit,
/// 2 wardrobe, 3 body, 4 moves); `None` for the first and the last row.
pub fn lead_row(k: usize) -> Option<(usize, usize)> {
    (1..=10).contains(&k).then(|| ((k - 1) / 5, (k - 1) % 5))
}

fn on_off(on: bool) -> &'static str {
    if on { tr("on") } else { tr("off") }
}

fn who(lead: usize) -> String {
    let i = settings::character_index(lead);
    let c = settings::character(lead);
    let mut s = c.name.to_string();
    if settings::other_kind(lead, i) {
        s = format!("{s} ({})", tr("experimental"));
    }
    if i != 0 && !wears::in_session() {
        s = format!("{s} ({})", tr("after a save and load"));
    }
    if i != 0 && wears::status(lead) == wears::NOT_FOUND {
        s = format!("{s} ({})", tr("cannot be worn"));
    }
    s
}

fn looks(lead: usize) -> usize {
    wears::looks(lead).max(settings::look(lead) + 1).max(1)
}

pub fn label(k: usize) -> String {
    match (k, lead_row(k)) {
        (0, _) => format!("{}: {}", tr("Play as someone else"), on_off(!settings::restore())),
        (_, Some((l, 0))) => format!("{}: {} {}", LEAD_NAMES[l], tr("plays as"), who(l)),
        (_, Some((l, 1))) => format!("{}: {} {} / {}", LEAD_NAMES[l], tr("outfit"), settings::look(l) + 1, looks(l)),
        (_, Some((l, 2))) => format!("{}: {} {}", LEAD_NAMES[l], tr("the game's wardrobe"), on_off(settings::wardrobe(l) != Wardrobe::Off)),
        (_, Some((l, 3))) => format!("{}: {} {}", LEAD_NAMES[l], tr("body"), if settings::body_theirs(l) { tr("theirs") } else { tr("own") }),
        (_, Some((l, _))) => format!("{}: {} {}", LEAD_NAMES[l], tr("moves"), match settings::moves(l) {
            1 => tr("the other lead's"),
            2 => tr("theirs"),
            _ => tr("own"),
        }),
        _ => format!("{}: {}", tr("Swap places"), on_off(settings::swap_places())),
    }
}

/// Where a slider row stands: (place, how many).
pub fn slider(k: usize) -> Option<(usize, usize)> {
    match lead_row(k)? {
        (l, 0) => Some((settings::character_index(l), settings::roster(l).len())),
        (l, 1) => Some((settings::look(l), looks(l))),
        (l, 4) => Some((settings::moves(l) as usize, 3)),
        _ => None,
    }
}

/// Left (`fwd` false), or Right and Enter: one on (a switch row turns over).
pub fn step(k: usize, fwd: bool) -> String {
    let turn = |v: usize, n: usize| if fwd { (v + 1) % n } else { (v + n - 1) % n };
    match (k, lead_row(k)) {
        (0, _) => settings::set_restore(!settings::restore()),
        (_, Some((l, 0))) => settings::set_character(l, turn(settings::character_index(l), settings::roster(l).len())),
        (_, Some((l, 1))) => settings::set_look(l, turn(settings::look(l), looks(l))),
        (_, Some((l, 2))) => settings::set_wardrobe(l, if settings::wardrobe(l) == Wardrobe::Off { if l == 0 { Wardrobe::Auto } else { Wardrobe::On } } else { Wardrobe::Off }),
        (_, Some((l, 3))) => settings::set_body(l, !settings::body_theirs(l)),
        (_, Some((l, _))) => settings::set_moves(l, turn(settings::moves(l) as usize, 3) as u8),
        _ => settings::set_swap_places(!settings::swap_places()),
    }
    let note = match lead_row(k) {
        Some((_, 3 | 4)) => format!(" ({})", tr("after a save and load")),
        _ => String::new(),
    };
    format!("{}{note}", label(k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_map_to_leads() {
        assert_eq!(lead_row(0), None);
        assert_eq!(lead_row(1), Some((0, 0)));
        assert_eq!(lead_row(5), Some((0, 4)));
        assert_eq!(lead_row(6), Some((1, 0)));
        assert_eq!(lead_row(10), Some((1, 4)));
        assert_eq!(lead_row(11), None);
    }
}
