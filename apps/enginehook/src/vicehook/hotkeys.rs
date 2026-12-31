//! From EngineHook Revamped 0.1.4 (Volteone and contributors, GPL-3.0-or-later).
//!
//! One hotkey for the add-ons: F6 opens Kerosene's menu, and nothing else of
//! Kerosene or ViceHook is on a key. Left to themselves both take keys the
//! program has too (Kerosene F9, ViceHook F8), and a player's older settings
//! files do the same, so the files are put right before ViceHook loads.
//!
//! The first time every key in them is replaced. After that only a key that is
//! missing or automatic is: one the player picks in Kerosene's menu stays.
use enginehook_contract::durable;
use std::path::Path;

/// In the `mods` folder once the first time is over.
const DONE: &str = ".one-hotkey";

type Wanted = (&'static str, &'static str);

/// `Kerosene/settings.ini`. A key left out or on `auto` is one of Kerosene's choice.
const KEROSENE: [Wanted; 17] = [
    ("menu_key", "F6"),
    ("clean_key", "none"),
    ("ghost_key", "none"),
    ("noclip_key", "none"),
    ("first_person_key", "none"),
    ("waypoint_key", "none"),
    ("undo_teleport_key", "none"),
    ("auto_drive_key", "none"),
    ("vehicle_jump_key", "none"),
    ("restore_character_key", "none"),
    ("spooner_key", "none"),
    ("search_key", "none"),
    ("favorites_key", "none"),
    ("favorite_row_key", "none"),
    ("noclip_faster_key", "none"),
    ("noclip_slower_key", "none"),
    ("screenshot_key", "none"),
];

/// `ViceHook.ini`, section `[keys]`: the console, the plugin reload, and the
/// key that starts without plugins when it is held.
const VICEHOOK: [Wanted; 3] = [("console_key", "none"), ("reload_key", "none"), ("safe_key", "none")];

/// Puts the settings files in `folder` right. Call before ViceHook is loaded.
pub(super) fn settle(folder: &Path) {
    let done = folder.join(DONE);
    let all = !done.exists();
    let mut settled = file(&folder.join("ViceHook.ini"), &VICEHOOK, Some("keys"), all);
    if folder.join("Kerosene.asi").is_file() {
        let own = folder.join("Kerosene");
        let kerosene = std::fs::create_dir_all(&own)
            .map_err(|e| format!("Kerosene: {e}"))
            .and_then(|()| file(&own.join("settings.ini"), &KEROSENE, None, all));
        settled = settled.and(kerosene);
    }
    if all && settled.is_ok() {
        settled = durable::save(&done, "The add-ons' old hotkeys were taken out once. Leave this file.\r\n")
            .map_err(|e| format!("{DONE}: {e}"));
    }
    if let Err(why) = settled {
        tracing::warn!("vicehook: hotkeys not settled: {why}");
    }
}

fn file(path: &Path, keys: &[Wanted], section: Option<&str>, all: bool) -> Result<(), String> {
    let said = |why: String| format!("{}: {why}", path.display());
    let old = match std::fs::read(path) {
        Ok(bytes) => String::from_utf8(bytes).map_err(|_| said("not UTF-8 text".to_owned()))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(said(e.to_string())),
    };
    let new = text(&old, keys, section, all);
    if new == old {
        return Ok(());
    }
    durable::save(path, &new).map_err(|e| said(e.to_string()))?;
    tracing::info!(file = %path.display(), "vicehook: hotkeys settled");
    Ok(())
}

/// `old` with `keys` as wanted: all of them, or only those missing, empty or
/// `auto`. Every other line stays. With a `section` only its lines count.
fn text(old: &str, keys: &[Wanted], section: Option<&str>, all: bool) -> String {
    let old = old.strip_prefix('\u{feff}').unwrap_or(old);
    let end = if old.is_empty() || old.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = Vec::new();
    let mut seen = vec![false; keys.len()];
    let mut inside = section.is_none();
    // Where missing keys go: below the section's name, else at the end.
    let mut below = None;
    for line in old.lines() {
        let body = line.trim();
        if let Some(name) = section
            && let Some(head) = body.strip_prefix('[')
        {
            inside = head.split(']').next().is_some_and(|head| head.trim().eq_ignore_ascii_case(name));
            lines.push(line.to_owned());
            if inside && below.is_none() {
                below = Some(lines.len());
            }
            continue;
        }
        let known = body
            .split_once('=')
            .filter(|_| inside && !body.starts_with(['#', ';']))
            .and_then(|(key, value)| {
                let at = keys.iter().position(|(name, _)| key.trim().eq_ignore_ascii_case(name))?;
                Some((at, value.trim()))
            });
        match known {
            Some((at, value)) => {
                seen[at] = true;
                let (name, wanted) = keys[at];
                let replace = all || value.is_empty() || value.eq_ignore_ascii_case("auto");
                lines.push(if replace { format!("{name}={wanted}") } else { line.to_owned() });
            }
            None => lines.push(line.to_owned()),
        }
    }
    let missing = keys.iter().zip(&seen).filter(|(_, seen)| !**seen).map(|((name, wanted), _)| format!("{name}={wanted}"));
    let missing: Vec<String> = missing.collect();
    if !missing.is_empty() {
        let at = below.unwrap_or_else(|| {
            lines.extend(section.map(|name| format!("[{name}]")));
            lines.len()
        });
        drop(lines.splice(at..at, missing));
    }
    let mut new = lines.join(end);
    new.push_str(end);
    new
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_kerosene_file_keeps_everything_but_its_keys() {
        // The file of the first releases, and one Kerosene wrote itself.
        let new = text("# mine\r\nmenu_key=F4\r\nclean_key=Home\r\n", &KEROSENE, None, true);
        assert!(new.starts_with("# mine\r\nmenu_key=F6\r\nclean_key=none\r\nghost_key=none\r\n"), "{new}");
        assert_eq!(new.lines().count(), 1 + KEROSENE.len());
        let new = text("accent=3\nghost_key=auto\nmenu_pad=auto\n", &KEROSENE, None, true);
        assert!(new.starts_with("accent=3\nghost_key=none\nmenu_pad=auto\nmenu_key=F6\n"), "{new}");
        assert_eq!(text(&new, &KEROSENE, None, true), new, "a second time changes nothing");
    }

    #[test]
    fn later_only_an_automatic_or_missing_key_is_replaced() {
        let new = text("menu_key=F3\nghost_key=auto\nnoclip_key=K\nsearch_key=\n", &KEROSENE, None, false);
        assert!(new.starts_with("menu_key=F3\nghost_key=none\nnoclip_key=K\nsearch_key=none\nclean_key=none\n"), "{new}");
    }

    #[test]
    fn vicehooks_keys_are_those_of_its_section() {
        let new = text("[keys]\r\nreload_key=Insert\r\n\r\n[textures]\r\nstorage_hook=0\r\n", &VICEHOOK, Some("keys"), true);
        assert_eq!(new, "[keys]\r\nconsole_key=none\r\nsafe_key=none\r\nreload_key=none\r\n\r\n[textures]\r\nstorage_hook=0\r\n");
        let new = text("[debug]\nsafe_key=1\n", &VICEHOOK, Some("keys"), true);
        assert_eq!(new, "[debug]\nsafe_key=1\n[keys]\nconsole_key=none\nreload_key=none\nsafe_key=none\n");
    }

    #[test]
    fn the_first_time_is_once() {
        let dir = tempfile::tempdir().unwrap();
        let kerosene = dir.path().join("Kerosene").join("settings.ini");
        std::fs::write(dir.path().join("Kerosene.asi"), []).unwrap();
        settle(dir.path());
        assert!(dir.path().join(DONE).is_file() && dir.path().join("ViceHook.ini").is_file());
        assert!(std::fs::read_to_string(&kerosene).unwrap().starts_with("menu_key=F6\r\n"));
        std::fs::write(&kerosene, "menu_key=F3\r\n").unwrap();
        settle(dir.path());
        assert!(std::fs::read_to_string(&kerosene).unwrap().starts_with("menu_key=F3\r\nclean_key=none\r\n"));
    }
}
