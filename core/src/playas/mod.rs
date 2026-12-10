// Protagonist Swap Mod by Sweet-Victory (GPL-3.0-or-later), https://github.com/Sweet-Victory/protagonist-swap-mod, ported into Palmline (based on worldsmith by worldsmithh): see NOTICE.md.
// Palmline changes (GPL-3.0-or-later): this file is Palmline's, in place of the mod's own lib.rs and its winmm.dll way in.

//! Play as: Lucia or Jason plays as another story character, the Protagonist Swap Mod (alpha 2.1)
//! by Sweet-Victory inside Palmline. `wears`, `hook`, `settings` and `mem` are the mod's own; this
//! file starts them the way the mod's DLL did, and stops them before Palmline's core is unloaded.
//!
//! The hooks are only placed once a character is chosen for a lead (in the menu or in
//! `protagonist-swap.ini`), and only after the code at their places has looked as this game
//! build has it for three seconds. The list of characters is the data file
//! `story-characters.tsv` (built outside this repository, like Palmline's other data lists).

pub mod hook;
pub mod mem;
pub mod settings;
pub mod wears;

use crate::locate::Game;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Where the data file comes from, for the log when it is missing.
pub const DATA: &str = "story-characters.tsv";

/// One line of the data file: id, name, 64-bit model key, kind (f, m or ?).
pub fn parse_roster(text: &str) -> Vec<(String, String, u64, u8)> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut f = l.split('\t');
            let (id, name, key, kind) = (f.next()?.trim(), f.next()?.trim(), f.next()?.trim(), f.next()?.trim());
            let key = u64::from_str_radix(key.trim_start_matches("0x").replace('_', "").as_str(), 16).ok()?;
            let kind = match kind {
                "f" => b'f',
                "m" => b'm',
                _ => b'?',
            };
            (!id.is_empty() && !name.is_empty()).then(|| (id.to_string(), name.to_string(), key, kind))
        })
        .collect()
}

/// Every story character the data file lists (empty without it: then a lead can only be
/// themselves or the other lead).
pub fn roster() -> &'static [(&'static str, &'static str, u64, u8)] {
    static ALL: OnceLock<Vec<(&'static str, &'static str, u64, u8)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let Some(text) = crate::props::data_text(DATA) else {
            crate::log::line(&format!("play as: no {DATA}: only the two leads can be picked"));
            return Vec::new();
        };
        let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
        parse_roster(&text).into_iter().map(|(i, n, k, t)| (leak(i), leak(n), k, t)).collect()
    })
}

/// Whether a lead plays as someone else, so the hooks are needed.
pub fn wanted() -> bool {
    (0..settings::LEADS).any(|l| settings::character_index(l) != 0)
}

static PLACED: AtomicBool = AtomicBool::new(false);
static GAVE_UP: AtomicBool = AtomicBool::new(false);
static READY_SINCE: Mutex<Option<Instant>> = Mutex::new(None);
static LAST: Mutex<Option<Instant>> = Mutex::new(None);

/// Whether the hooks are in (for the menu).
pub fn active() -> bool {
    PLACED.load(Relaxed)
}

/// Palmline's worker, every 50 ms, and its start-up wait (once a second, before the first session,
/// as the mod's own DLL did): the hooks go in once a character is chosen and their places have
/// looked right for three seconds; once a second the settings file is read again and lent
/// records are given back.
pub fn tick(g: &Game) {
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if last.is_some_and(|t| t.elapsed() < Duration::from_millis(250)) {
        return;
    }
    let second = last.is_none_or(|t| t.elapsed() >= Duration::from_secs(1)) || !PLACED.load(Relaxed);
    *last = Some(Instant::now());
    drop(last);
    if second {
        if let Some(line) = settings::reload() {
            crate::log::line(&format!("play as: {line}"));
        }
    }
    let base = g.base as usize;
    if !PLACED.load(Relaxed) {
        if GAVE_UP.load(Relaxed) || !wanted() {
            return;
        }
        let mut since = READY_SINCE.lock().unwrap_or_else(|e| e.into_inner());
        if !wears::code_ready(base) {
            *since = None;
            return;
        }
        let steady = since.get_or_insert_with(Instant::now).elapsed() >= Duration::from_secs(3);
        drop(since);
        if steady {
            match wears::install(base) {
                Ok(()) => PLACED.store(true, Relaxed),
                Err(e) => {
                    GAVE_UP.store(true, Relaxed);
                    crate::log::line(&format!("play as: the hooks were NOT placed, it stays off: {e}"));
                }
            }
        }
    } else if second {
        wears::body_give_back(None, true);
    }
}

/// Before Palmline's core is unloaded: the hooks come off (the game's own bytes go back).
pub fn stop() {
    if !PLACED.swap(false, Relaxed) {
        return;
    }
    match wears::remove() {
        Ok(n) => crate::log::line(&format!("play as: {n} hooks taken off")),
        Err(e) => crate::log::line(&format!("play as: the hooks could NOT be taken off: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roster_lines_are_read() {
        let r = parse_roster("# id\tname\tkey\tkind\nabel\tAbel\t0xf9b2513afa3db54c\tm\nalex\tAlex\t0x82c9_b129_7f82_b78f\t?\nbroken line\n\tNo id\t0x1\tf\n");
        assert_eq!(r, vec![("abel".into(), "Abel".into(), 0xf9b2_513a_fa3d_b54c, b'm'), ("alex".into(), "Alex".into(), 0x82c9_b129_7f82_b78f, b'?')]);
    }
}
