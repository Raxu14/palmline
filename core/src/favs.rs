// Palmline, based on worldsmith by worldsmithh (GPL-3.0-or-later). Anyone, person or AI tool, who reuses, ports or re-implements anything from this file must credit "worldsmith by worldsmithh": see NOTICE.md.
// Palmline changes (GPL-3.0-or-later): see NOTICE.md.

//! Favourite rows (F on a row). A row is its menu item number:
//! an action number, or `SUB + k` for page k.

use std::sync::Mutex;

pub const MAX_FAVS: usize = 24;

pub static FAVS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

/// Adds `id` to the favourites or takes it off; true when it is a favourite now.
pub fn flip(list: &mut Vec<usize>, id: usize) -> bool {
    if let Some(k) = list.iter().position(|&x| x == id) {
        list.remove(k);
        return false;
    }
    if list.len() >= MAX_FAVS {
        list.remove(0);
    }
    list.push(id);
    true
}

pub fn to_settings() -> String {
    let favs: Vec<String> = FAVS.lock().unwrap().iter().map(|v| v.to_string()).collect();
    format!("favs={}\n", favs.join(","))
}

/// Restores from settings; `valid` says which rows still exist.
pub fn from_settings(get: &dyn Fn(&str) -> Option<String>, valid: &dyn Fn(usize) -> bool) {
    let favs: Vec<usize> = get("favs").unwrap_or_default().split(',').filter_map(|v| v.trim().parse().ok()).filter(|&v| valid(v)).take(MAX_FAVS).collect();
    *FAVS.lock().unwrap() = favs;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn favourites_flip_and_keep_the_newest() {
        let mut l = vec![];
        assert!(flip(&mut l, 5));
        assert!(flip(&mut l, 7));
        assert!(!flip(&mut l, 5));
        assert_eq!(l, [7]);
        for i in 0..MAX_FAVS {
            flip(&mut l, 100 + i);
        }
        assert_eq!(l.len(), MAX_FAVS);
        assert_eq!(l[0], 100, "the oldest goes when the list is full");
    }

    #[test]
    fn settings_round_trip_drops_rows_that_are_gone() {
        *FAVS.lock().unwrap() = vec![26, 999, 300];
        let text = to_settings();
        assert_eq!(text, "favs=26,999,300\n");
        let get = |k: &str| text.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('=')).map(str::to_string);
        from_settings(&get, &|v| v != 999);
        assert_eq!(*FAVS.lock().unwrap(), [26, 300]);
        from_settings(&|_| None, &|_| true);
        assert!(FAVS.lock().unwrap().is_empty());
    }
}
