//! What this program wrote into the title and into its own jump pages, to tell
//! later whether other code changed it: a mod with code of its own can patch
//! the same function. The writers name each place ([`note`]); no place is
//! written once the title runs ([`crate::phase`]), so the bytes that
//! [`Placed::now`] keeps before foreign code is loaded are the right ones.
//! Rows of title data ([`crate::patch_data`]) are not among them: the title
//! may write those itself.

use std::sync::Mutex;

static PLACES: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());

/// `len` bytes at `at` are ours from here on.
pub fn note(at: usize, len: usize) {
    PLACES.lock().unwrap_or_else(|e| e.into_inner()).push((at, len));
}

/// Every place of ours with its bytes.
pub struct Placed(Vec<(usize, Box<[u8]>)>);

/// A place of ours that no longer holds the bytes we wrote there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Changed {
    /// The start of the place.
    pub place: usize,
    /// The first byte in the place that changed.
    pub at: usize,
}

fn byte(at: usize) -> u8 {
    // SAFETY: a noted place is code or data of the title's image or a page of
    // ours; both stay mapped for the life of the process. Another thread may
    // be writing it: one byte, never kept as a reference.
    unsafe { (at as *const u8).read_volatile() }
}

impl Placed {
    pub fn now() -> Placed {
        Placed::of(&PLACES.lock().unwrap_or_else(|e| e.into_inner()))
    }

    fn of(places: &[(usize, usize)]) -> Placed {
        Placed(places.iter().map(|&(at, len)| (at, (at..at + len).map(byte).collect())).collect())
    }

    pub fn count(&self) -> usize {
        self.0.len()
    }

    /// The first byte that is no longer ours.
    pub fn changed(&self) -> Option<usize> {
        self.0.iter().find_map(|(at, was)| was.iter().enumerate().find(|(i, b)| byte(at + i) != **b).map(|(i, _)| at + i))
    }

    /// Every place of ours that no longer holds our bytes, with its first changed byte.
    pub fn changed_places(&self) -> Vec<Changed> {
        self.0
            .iter()
            .filter_map(|(place, was)| {
                was.iter()
                    .enumerate()
                    .find(|(i, b)| byte(place + i) != **b)
                    .map(|(i, _)| Changed { place: *place, at: place + i })
            })
            .collect()
    }

    /// Stops guarding the place at `place`: another writer took it over and was allowed to.
    pub fn release(&mut self, place: usize) {
        self.0.retain(|(at, _)| *at != place);
    }
}

#[cfg(test)]
mod tests;
