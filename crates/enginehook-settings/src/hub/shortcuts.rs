//! The program's own keys in force (`enginehook-keys.ini`, the actions of
//! [`When::Program`](enginehook_keys::bindings::When::Program)): which action a
//! key is, for the title window's messages and for the poll that hides them
//! from the title, and the key's name for the texts that say it. Until
//! [`use_keys`] they are the defaults.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering};

use enginehook_keys::bindings::{ACTIONS, Action, Bindings, OWN_BY_DEFAULT, key_name};

use super::{FRAME_LOG, MENU_OPEN, pointer};
use crate::input;

/// By key, the place in [`ACTIONS`] plus one of the action that has it; 0:
/// none (one relaxed load a held key and poll).
static OWNER: [AtomicU8; 256] = {
    let mut owner = [const { AtomicU8::new(0) }; 256];
    let mut key = 0;
    while key < owner.len() {
        owner[key] = AtomicU8::new(OWN_BY_DEFAULT[key]);
        key += 1;
    }
    owner
};

/// The bindings the names are taken from, and the letters as the keyboard
/// prints them.
static NAMED: Mutex<Option<(Bindings, [u8; 26])>> = Mutex::new(None);

/// Takes the keys of a file just read; `printed`: the letters by their place,
/// as this keyboard prints them.
pub fn use_keys(bindings: &Bindings, printed: [u8; 26]) {
    for (key, owner) in (0..=u8::MAX).zip(&OWNER) {
        owner.store(bindings.own(key).map_or(0, |action| action as u8 + 1), Ordering::Relaxed);
    }
    *NAMED.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some((*bindings, printed));
    // The menu may be open, and names a key.
    pointer::touch();
}

/// The program's own action that has `key`. The frame log's is nobody's while
/// nothing records ([`super::on_frame_log_key`]).
#[inline]
pub fn action(key: u8) -> Option<Action> {
    let at = OWNER[usize::from(key)].load(Ordering::Relaxed).checked_sub(1)?;
    let action = ACTIONS[usize::from(at)].action;
    (action != Action::RecordFrames || FRAME_LOG.get().is_some()).then_some(action)
}

/// What a press of `key` does in the title's window. In the open menu the keys
/// it is steered with stay its own: whatever the player chose, it can be used
/// and Esc closes it.
pub fn pressed(key: u8) -> Option<Action> {
    let steers = MENU_OPEN.load(Ordering::Relaxed) && input::from_vk(u32::from(key), false).is_some();
    action(key).filter(|_| !steers)
}

/// The first key of `action` as the keyboard prints it, for a text; `None`: it
/// has none.
pub fn name(action: Action) -> Option<String> {
    let named = NAMED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (bindings, printed) = named.unwrap_or((Bindings::default(), std::array::from_fn(|i| b'A' + i as u8)));
    let first = bindings.keys(action).iter().next()?;
    Some(printed_name(first, &printed))
}

/// The name of `key`, a letter as the keyboard prints it.
pub fn printed_name(key: u8, printed: &[u8; 26]) -> String {
    match key {
        b'A'..=b'Z' => char::from(printed[usize::from(key - b'A')]).to_string(),
        _ => key_name(key),
    }
}
