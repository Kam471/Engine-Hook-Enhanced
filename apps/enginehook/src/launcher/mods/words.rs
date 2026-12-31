//! The texts of the Mods page, as [`super::super::words`] has those of the
//! others: one function a text, `room: N` where its place holds about N
//! letters. What is said about a mod is in `enginehook_mods::texts`.

/// room: 22
pub(in super::super) fn rail() -> &'static str {
    "Mods"
}

pub(super) fn title() -> &'static str {
    "Mods"
}

/// room: 105
pub(super) fn note() -> &'static str {
    "Mods are used in the order of their numbers. When two change the same file, the later one wins."
}

/// room: 20
pub(super) fn open_folder() -> &'static str {
    "Open mods folder"
}

/// room: 20
pub(super) fn turn_on_again() -> &'static str {
    "Turn mods on again"
}

pub(super) fn held_title() -> &'static str {
    "Mods are off after the last game"
}

pub(super) fn reading() -> &'static str {
    "Reading the mods folder"
}

/// In place of a mod's state, right after its switch was used.
pub(super) fn checking() -> &'static str {
    "Checking"
}

pub(super) fn no_folders() -> &'static str {
    "The settings file for the folders must be corrected first: see the Play page"
}

pub(super) fn empty() -> &'static str {
    "No mods installed"
}

pub(super) fn empty_how() -> &'static str {
    "Press \"Open mods folder\" and put each mod in there as it came: one folder or one zip for each. The list is read again when you come back to this window."
}

/// A mod was dropped on the window.
pub(in super::super) fn dropped() -> &'static str {
    "Nothing was added. Press \"Open mods folder\" and put the mod in that folder."
}

/// Under [`held_title`], beside the button. The log's own sentence sends the
/// player to this page.
pub(super) fn held() -> &'static str {
    "It stopped or crashed with mods in use, so the next start keeps every mod off until you turn them on again. If you suspect one, switch it off first."
}

/// `source`: the name in the mods folder.
pub(super) fn details(version: &str, author: &str, source: &str) -> String {
    match (version, author) {
        ("", "") => format!("In the mods folder: {source}"),
        (version, "") => format!("Version {version}. In the mods folder: {source}"),
        ("", author) => format!("By {author}. In the mods folder: {source}"),
        (version, author) => format!("Version {version}, by {author}. In the mods folder: {source}"),
    }
}

pub(super) fn more_reasons(count: usize) -> String {
    format!("And more of this kind ({count}): the game's log names each.")
}

/// room: 200
pub(super) fn foot() -> &'static str {
    "A switch is saved at once and counts from the next start of the game. Nothing in the mods or in the game's folder is changed."
}

/// room: 200
pub(super) fn foot_running() -> &'static str {
    "The game or its preparation is running: a change counts from the next start of the game."
}

// Mods with their own code. No text here may promise safety: there is none.

/// room: 60
pub(super) fn code_title() -> &'static str {
    "Mods with their own code (DLL, ASI)"
}

pub(super) fn code_about() -> &'static str {
    "Only .dll and .asi files put right in the mods folder, not inside a mod's folder or zip. They are loaded only when this is on and you allowed each file."
}

pub(super) fn code_unreadable() -> &'static str {
    "The list of what you allowed cannot be read, so nothing is allowed. Turning this on begins a new list."
}

pub(super) fn code_elevated() -> &'static str {
    "EngineHook runs as administrator now. A game started from here loads none of these mods: start EngineHook normally."
}

pub(super) fn code_all_off() -> &'static str {
    "Off"
}

pub(super) fn code_allowed() -> &'static str {
    "Allowed: its code runs in the next game"
}

pub(super) fn code_not_allowed() -> &'static str {
    "Off: you have not allowed this file"
}

pub(super) fn code_changed() -> &'static str {
    "Off: this is not the file you allowed, it has changed since. Allow it again only if you changed it yourself."
}

pub(super) fn code_never(why: &str) -> String {
    format!("Never loaded: {why}.")
}

pub(super) fn size(bytes: u64) -> String {
    match bytes {
        0..1024 => format!("{bytes} bytes"),
        1024..1_048_576 => format!("{} KB", bytes / 1024),
        _ => format!("{}.{} MB", bytes >> 20, (bytes & 0xF_FFFF) * 10 >> 20),
    }
}

pub(super) fn not_signed() -> &'static str {
    "Not signed: nobody vouches for who made it"
}

pub(super) fn signed_by(who: &str) -> String {
    if who.is_empty() { "Signed".to_owned() } else { format!("Signed by {who}") }
}

pub(super) fn badly_signed() -> &'static str {
    "Its signature is not valid, or Windows does not trust it"
}

/// room: 60
pub(super) fn ask_all() -> &'static str {
    "Turn on mods with their own code?"
}

/// room: 60
pub(super) fn ask_file() -> &'static str {
    "Let this file run its code?"
}

pub(super) fn file_named(name: &str) -> String {
    format!("File: {name}")
}

pub(super) fn danger() -> &'static str {
    "This can be dangerous. These mods run other people's code on your computer. That code can do whatever you can: read, change and delete your files, take your passwords, install other programs, use the internet."
}

pub(super) fn danger_advice() -> &'static str {
    "EngineHook cannot check what the code does and cannot stop it. Say yes only if you trust who made it and the place you got it from. A signature or a virus scan is no proof."
}

pub(super) fn then_each() -> &'static str {
    "Nothing is loaded yet after this: you then allow each file by itself."
}

pub(super) fn then_this() -> &'static str {
    "This counts for exactly this file, from the next start of the game. If the file changes, you are asked again."
}

/// room: 32
pub(super) fn yes_all() -> &'static str {
    "Yes, turn them on"
}

/// room: 32
pub(super) fn yes_file() -> &'static str {
    "Yes, let its code run"
}

/// room: 20
pub(super) fn no() -> &'static str {
    "No"
}
