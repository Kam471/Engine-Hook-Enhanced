//! What a streamed texture holds: which mips a producer (an upload or a stored
//! load) wrote, on whose proof, of which asset, and the texture it takes over
//! from. Lives in the host texture, the one owner, and is dropped with it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};

use enginehook_contract::proof::Proof;
use enginehook_core::resources::{Content, Key};

/// The mips a producer wrote, every array slice of each, with the proof of
/// their own producers alone: a mip that stands does not wait for one still on
/// its way beside it. A mip is marked only after its producer's proof is known,
/// so a mip found here is complete once [`Resident::covers`]' proof is reached.
/// Only streamed textures have marks: they are made at the first one.
/// With them goes the name of the asset the mips are from ([`Content`]).
#[derive(Default)]
pub struct Resident {
    marks: OnceLock<Box<Marks>>,
}

#[derive(Default)]
struct Marks {
    held: Mutex<Held>,
    content: OnceLock<Content>,
    /// Another texture holds everything this one does.
    superseded: AtomicBool,
}

/// Mips a thread of ours is still reading or copying: it is made when they are
/// asked for and ends with the proof of what wrote them. Nothing of a ticket
/// waits for a thread of the title, so whoever waits for one goes on.
#[derive(Default)]
pub struct Ticket {
    proof: Mutex<Option<Proof>>,
    ended: Condvar,
}

impl Ticket {
    /// The mips were written (or their texture is gone: [`Proof::NONE`]).
    pub fn end(&self, proof: Proof) {
        *self.proof.lock().unwrap_or_else(PoisonError::into_inner) = Some(proof);
        self.ended.notify_all();
    }

    /// Blocks until [`Self::end`]; its proof.
    pub fn wait(&self) -> Proof {
        let mut proof = self.proof.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            if let Some(proof) = *proof {
                return proof;
            }
            proof = self.ended.wait(proof).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// What a range of mips waits for ([`Resident::standing`]).
#[derive(Default)]
pub struct Standing {
    /// The proof of the mips already written, or handed to the card.
    pub proof: Proof,
    /// Whoever still works on the others.
    pub coming: Vec<Arc<Ticket>>,
}

#[derive(Default)]
struct Held {
    /// Mips on their way that nobody has handed to the card yet.
    coming: Vec<(u32, Arc<Ticket>)>,
    /// Mips written together, and by whom. No mip is in two of them.
    parts: Vec<(u32, Proof)>,
    /// [`Resident::take_over`].
    before: Option<Key>,
}

impl Marks {
    fn held(&self) -> MutexGuard<'_, Held> {
        // Every change is whole before a panic could leave it.
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Resident {
    /// The mask of mips `first..first + count` (mips past 31 never mark).
    pub fn mask(first: u32, count: u32) -> u32 {
        if first >= 32 || count == 0 {
            return 0;
        }
        let end = first.saturating_add(count).min(32);
        let high = if end == 32 { u32::MAX } else { (1u32 << end) - 1 };
        high & !((1u32 << first) - 1)
    }

    fn marks(&self) -> &Marks {
        self.marks.get_or_init(Box::default)
    }

    /// Producers proven by `proof` wrote `mask` (every slice). A mip written
    /// before keeps its first producers too.
    pub fn mark(&self, mask: u32, proof: Proof) {
        let mut held = self.marks().held();
        let mut new = mask;
        let mut again = Vec::new();
        for (mips, by) in &mut held.parts {
            let twice = *mips & mask;
            if twice != 0 {
                *mips &= !twice;
                new &= !twice;
                again.push((twice, by.and(proof)));
            }
        }
        held.parts.retain(|&(mips, _)| mips != 0);
        held.parts.append(&mut again);
        if new != 0 {
            // Two at most, as a rule: what was copied in and what was loaded.
            held.parts.reserve_exact(1);
            held.parts.push((new, proof));
        }
    }

    /// The mips `mask` are on their way: until [`Self::arrive`] they count as
    /// not resident.
    pub fn expect(&self, mask: u32, ticket: Arc<Ticket>) {
        self.marks().held().coming.push((mask, ticket));
    }

    /// What `ticket` stood for was written and marked.
    pub fn arrive(&self, ticket: &Arc<Ticket>) {
        self.marks().held().coming.retain(|(_, other)| !Arc::ptr_eq(other, ticket));
    }

    /// Every mip of `mask` is resident or on its way: what is to be waited
    /// for. `None` when one of them is neither.
    pub fn standing(&self, mask: u32) -> Option<Standing> {
        let held = self.marks.get()?.held();
        let mut standing = Standing::default();
        let mut mips = 0;
        for (theirs, ticket) in held.coming.iter().filter(|(theirs, _)| theirs & mask != 0) {
            mips |= theirs;
            standing.coming.push(Arc::clone(ticket));
        }
        for &(theirs, by) in held.parts.iter().filter(|(theirs, _)| theirs & mask != 0) {
            mips |= theirs;
            standing.proof = standing.proof.and(by);
        }
        (mask != 0 && mips & mask == mask).then_some(standing)
    }

    /// The proof that completes `mask` when every mip of it is resident: that
    /// of the producers of these mips.
    pub fn covers(&self, mask: u32) -> Option<Proof> {
        let held = self.marks.get()?.held();
        if held.coming.iter().any(|(theirs, _)| theirs & mask != 0) {
            return None;
        }
        let (mips, proof) = held
            .parts
            .iter()
            .filter(|(mips, _)| mips & mask != 0)
            .fold((0, Proof::NONE), |(all, proof), &(mips, by)| (all | mips, proof.and(by)));
        (mask != 0 && mips & mask == mask).then_some(proof)
    }

    /// Published in a slot in place of the texture `before` (`None`: the slot
    /// held none), which lives until this is told `None`.
    pub fn take_over(&self, before: Option<Key>) {
        self.marks().held().before = before;
    }

    /// The texture this one takes over from, while the slot still has both.
    pub fn before(&self) -> Option<Key> {
        self.marks.get()?.held().before
    }

    /// The mips are those of the asset `content`. A second, different name
    /// leaves the texture without one: it holds no single asset.
    pub fn name(&self, content: Content) {
        if *self.marks().content.get_or_init(|| content) != content {
            self.supersede();
        }
    }

    /// Nobody needs this texture's content any more: another holds it.
    pub fn supersede(&self) {
        if let Some(marks) = self.marks.get() {
            marks.superseded.store(true, Ordering::Release);
        }
    }

    /// The asset whose mips it holds, when it is worth keeping.
    pub fn content(&self) -> Option<Content> {
        let marks = self.marks.get()?;
        if marks.superseded.load(Ordering::Acquire) || marks.held().parts.is_empty() {
            return None;
        }
        marks.content.get().copied()
    }
}

#[cfg(test)]
mod tests {
    use enginehook_contract::plan::LoadLane;

    use super::*;

    fn load(value: u64) -> Proof {
        Proof::load(LoadLane::Textures, value)
    }

    /// The levels a slot already shows do not wait for the ones a later raise
    /// is still loading beside them.
    #[test]
    fn a_mip_waits_for_its_own_producers_alone() {
        let r = Resident::default();
        r.mark(Resident::mask(4, 5), Proof::copy(3));
        r.mark(Resident::mask(2, 2), load(9));
        assert_eq!(r.covers(Resident::mask(4, 5)), Some(Proof::copy(3)));
        assert_eq!(r.covers(Resident::mask(8, 1)), Some(Proof::copy(3)));
        assert_eq!(r.covers(Resident::mask(2, 1)), Some(load(9)));
        assert_eq!(r.covers(Resident::mask(3, 2)), Some(load(9).and(Proof::copy(3))), "across the two");
        assert_eq!(r.covers(Resident::mask(1, 2)), None);
        assert_eq!(r.covers(0), None);
    }

    #[test]
    fn a_mip_written_again_waits_for_both_and_its_neighbours_do_not() {
        let r = Resident::default();
        r.mark(Resident::mask(0, 4), load(1));
        r.mark(Resident::mask(3, 2), load(5).and(Proof::copy(2)));
        assert_eq!(r.covers(Resident::mask(0, 3)), Some(load(1)));
        assert_eq!(r.covers(Resident::mask(3, 1)), Some(load(5).and(Proof::copy(2))));
        assert_eq!(r.covers(Resident::mask(4, 1)), Some(load(5).and(Proof::copy(2))));
        r.mark(Resident::mask(0, 5), load(7));
        assert_eq!(r.covers(Resident::mask(0, 5)), Some(load(7).and(Proof::copy(2))));
        assert!(r.marks().held().parts.len() <= 32);
    }

    #[test]
    fn mips_on_their_way_are_waited_for_and_not_shown() {
        let r = Resident::default();
        r.mark(Resident::mask(4, 5), Proof::copy(3));
        let ticket = Arc::new(Ticket::default());
        r.expect(Resident::mask(2, 2), Arc::clone(&ticket));
        assert_eq!(r.covers(Resident::mask(2, 7)), None);
        assert_eq!(r.covers(Resident::mask(4, 5)), Some(Proof::copy(3)), "the ones it had are shown meanwhile");
        let standing = r.standing(Resident::mask(2, 7)).unwrap();
        assert_eq!((standing.proof, standing.coming.len()), (Proof::copy(3), 1));
        assert!(r.standing(Resident::mask(1, 8)).is_none(), "nobody was asked for mip 1");
        r.mark(Resident::mask(2, 2), Proof::copy(8));
        r.arrive(&ticket);
        ticket.end(Proof::copy(8));
        assert_eq!(standing.coming[0].wait(), Proof::copy(8));
        assert_eq!(r.covers(Resident::mask(2, 7)), Some(Proof::copy(8)));
    }

    #[test]
    fn a_texture_nobody_wrote_holds_no_content() {
        let r = Resident::default();
        r.name(Content(7));
        assert_eq!(r.content(), None);
        r.mark(1, load(1));
        assert_eq!(r.content(), Some(Content(7)));
        r.supersede();
        assert_eq!(r.content(), None);
    }

    #[test]
    fn it_names_the_texture_it_takes_over_from_until_told() {
        let r = Resident::default();
        assert_eq!(r.before(), None);
        let old = Key { index: 0, generation: 3 };
        r.take_over(Some(old));
        assert_eq!(r.before(), Some(old));
        r.take_over(None);
        assert_eq!(r.before(), None);
    }
}
