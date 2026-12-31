//! The program's own actions ([`When::Program`]) beside the title's.
//!
//! A key belongs to one side only: the program takes it at the window and the
//! title never sees it. So a key named for one of the program's own actions is
//! taken away from every other one here, as the file is read, and [`Lost`]
//! tells it. The line in the file stays: it counts again once the key is free.

use std::fmt;

use super::{ACTIONS, ALT_ENTER, About, Action, Bindings, Keys, MOST_KEYS, WHEEL_DOWN, WHEEL_UP, When, key_name};

/// The place of the first of the program's own in [`ACTIONS`].
const FIRST_OWN: usize = {
    let mut at = 0;
    while !matches!(ACTIONS[at].when, When::Program) {
        at += 1;
    }
    at
};

/// The actions that do something in the title. The program's own come after
/// them: what reads the held keys at every poll need not look at those.
pub const GAME_ACTIONS: &[About] = ACTIONS.split_at(FIRST_OWN).0;

/// By virtual key, the place in [`ACTIONS`] plus one of the program's own
/// action that has the key by default; 0: none.
pub const OWN_BY_DEFAULT: [u8; 256] = {
    let mut owner = [0; 256];
    let mut at = FIRST_OWN;
    while at < ACTIONS.len() {
        let mut k = 0;
        while k < MOST_KEYS {
            let key = ACTIONS[at].default.0[k];
            if key != 0 {
                owner[key as usize] = at as u8 + 1;
            }
            k += 1;
        }
        at += 1;
    }
    owner
};

/// Whether `action` can have `key`. The program's own are read from the
/// window's key messages: those name no button of the mouse and no wheel, and
/// Shift, Ctrl and Alt alone are held for other keys. Alt+Enter as one key is
/// known only there.
#[must_use]
pub fn fits(action: Action, key: u8) -> bool {
    if action.is_own() {
        !matches!(key, 0..=7 | WHEEL_UP | WHEEL_DOWN | 0x10..=0x12 | 0xA0..=0xA5)
    } else {
        key != ALT_ENTER
    }
}

/// A key that one of the program's own actions has, so that `action` does not
/// get it although its line or its default names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lost {
    pub action: Action,
    pub key: u8,
    pub to: Action,
}

impl fmt::Display for Lost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (key, to, action) = (key_name(self.key), self.to.about().name, self.action.about().name);
        write!(f, "{key} is EngineHook's own key {to}: {action} does not get it")
    }
}

/// A file as it was read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    /// The keys in force.
    pub bindings: Bindings,
    /// The keys as the lines have them, before one was lost to another action.
    pub written: Bindings,
    /// The lines that cannot be read: the default is used there.
    pub wrong: Vec<String>,
    pub lost: Vec<Lost>,
}

impl Read {
    #[must_use]
    pub fn of(text: &str) -> Read {
        let (written, wrong) = Bindings::lines(text);
        let (bindings, lost) = written.settled();
        Read { bindings, written, wrong, lost }
    }
}

impl Bindings {
    /// Which of the program's own actions has `key`; of two the first.
    #[must_use]
    pub fn own(&self, key: u8) -> Option<Action> {
        ACTIONS[FIRST_OWN..].iter().map(|a| a.action).find(|&action| self.keys(action).contains(key))
    }

    /// Without the keys an action cannot have because one of the program's own
    /// has them, and those keys.
    fn settled(&self) -> (Bindings, Vec<Lost>) {
        let (mut bindings, mut lost) = (*self, Vec::new());
        for about in ACTIONS {
            let action = about.action;
            let owner = |key: u8| self.own(key).filter(|&to| to != action);
            let kept: Vec<u8> = self.keys(action).iter().filter(|&key| owner(key).is_none()).collect();
            lost.extend(self.keys(action).iter().filter_map(|key| owner(key).map(|to| Lost { action, key, to })));
            bindings.set(action, Keys::of(&kept));
        }
        (bindings, lost)
    }
}
