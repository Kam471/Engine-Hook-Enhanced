//! What this PC has, for the first start's guide: the graphics card, the
//! memory, the processor. The card is the one the game will take, found as the
//! game finds it (`enginehook_adapter::device::recognise`): no graphics device is
//! made, so what only a device can answer (ray tracing, Resizable BAR) stays with
//! the game's start, which names it.

use enginehook_contract::sink::start_fact;
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Pc {
    /// The card the game takes, as its driver names it.
    pub card: Option<String>,
    /// The stop's name with which the program refuses that card.
    pub refused: Option<&'static str>,
    /// Bytes of memory the card has of its own.
    pub card_memory: Option<u64>,
    /// Bytes of memory.
    pub memory: Option<u64>,
    /// Bytes Windows can promise to programs: the memory and the page file.
    pub commit: Option<u64>,
    /// The processor has the instructions the program is built with.
    pub avx2: bool,
}

impl Pc {
    /// `refused` and `card_memory`: what the recognition of the card, done before,
    /// answered and how many bytes the card has of its own.
    pub fn look(refused: Option<&'static str>, card_memory: Option<u64>) -> Pc {
        let card = start_fact("gpu").map(|fact| crate::benchmark::card_name(&fact));
        let (memory, commit) = memory().unzip();
        Pc { card, refused, card_memory, memory, commit, avx2: std::arch::is_x86_feature_detected!("avx2") }
    }
}

fn memory() -> Option<(u64, u64)> {
    // SAFETY: a structure of the size it states.
    unsafe {
        let mut status: MEMORYSTATUSEX = std::mem::zeroed();
        status.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        (GlobalMemoryStatusEx(&mut status) != 0).then_some((status.ullTotalPhys, status.ullTotalPageFile))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_pc_answers() {
        let pc = Pc::look(None, None);
        assert!(pc.memory.is_some_and(|bytes| bytes > 1 << 30));
        assert!(pc.commit >= pc.memory);
        assert!(pc.avx2, "the tests' own PC runs the program");
    }
}
