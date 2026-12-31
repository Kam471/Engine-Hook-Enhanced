use super::*;

/// The card's clocks as a test sets them.
struct Clocks {
    issued: u64,
    retired: u64,
}

impl RetireClocks for Clocks {
    fn last_issued(&self) -> u64 {
        self.issued
    }
    fn completed(&self) -> u64 {
        self.retired
    }
    fn issued_all(&self) -> QueueUse {
        QueueUse::direct(self.issued)
    }
    fn completed_all(&self) -> QueueUse {
        QueueUse::direct(self.retired)
    }
    fn retired_all(&self) -> QueueUse {
        QueueUse::direct(self.retired)
    }
    fn bind_uploads(&self, _: std::sync::Arc<crate::resource::upload::UploadTimeline>) -> crate::error::Result<()> {
        Ok(())
    }
}

#[test]
fn what_was_replaced_waits_for_the_card_however_long_that_takes() {
    let mut left = Left::new();
    let since = Instant::now();
    left.0.push((since, Some(QueueUse::direct(7)), 'a'));
    left.0.push((since, Some(QueueUse::direct(9)), 'b'));
    let mut card = Clocks { issued: 9, retired: 9 };
    assert!(left.go(since + GONE / 2, Some(&card)).is_empty(), "a list being recorded may name it");
    card.retired = 7;
    assert_eq!(left.go(since + GONE * 9, Some(&card)), ['a'], "the card is not through with the other");
    card.retired = 9;
    assert_eq!(left.go(since + GONE * 9, Some(&card)), ['b']);
    // Without a card's clocks (tests) by the while alone.
    left.0.push((since, None, 'c'));
    assert_eq!(left.go(since + GONE, Some(&card)), ['c']);
    assert!(left.0.is_empty());
}
