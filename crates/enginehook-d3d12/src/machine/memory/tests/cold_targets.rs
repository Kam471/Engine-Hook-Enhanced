use super::*;

/// [`NOW`] is the module's own: one test at a time moves it.
static TIME: Mutex<()> = Mutex::new(());

fn at<R>(from: u64, run: impl FnOnce() -> R) -> R {
    let _one = TIME.lock().unwrap_or_else(PoisonError::into_inner);
    tick(from);
    run()
}

#[test]
fn what_was_never_used_goes_after_twenty_seconds() {
    at(1_000, || {
        let cold = Cold::new();
        cold.start(true);
        assert!(!cold.due(1_000 + NEVER_MS - 1) && cold.due(1_000 + NEVER_MS));
        cold.viewed();
        tick(5_000);
        cold.viewed();
        assert!(!cold.due(1_000 + NEVER_MS) && cold.due(5_000 + NEVER_MS), "somebody still makes views of it");
        cold.start(false);
        assert!(!cold.due(u64::MAX), "its heap's priority is not its own");
    });
}

#[test]
fn a_used_one_goes_after_thirty_seconds_only_when_its_readers_were_seen() {
    at(1_000, || {
        let cold = Cold::new();
        cold.start(true);
        cold.note(false);
        assert!(!cold.due(1_000 + REST_MS) && cold.unread(1_000 + REST_MS), "written, and nobody seen reading it");
        cold.note(true);
        assert!(!cold.due(1_000 + REST_MS - 1) && cold.due(1_000 + REST_MS) && !cold.unread(1_000 + REST_MS));
        cold.hide();
        assert!(!cold.due(1_000 + REST_MS) && cold.unread(1_000 + REST_MS), "a view of it is not known");
    });
}

#[test]
fn a_use_while_it_goes_keeps_it_here() {
    at(1_000, || {
        let cold = Cold::new();
        cold.start(true);
        let later = 1_000 + NEVER_MS;
        assert!(cold.send(later, || true) && cold.away.load(SeqCst));
        assert!(!cold.send(later, || unreachable!("it is away")));
        cold.start(true);
        assert!(!cold.send(later, || false) && !cold.away.load(SeqCst), "Windows refused");
        tick(later);
        cold.note(true);
        assert!(!cold.send(later, || unreachable!("used a moment ago")));
    });
}

/// Users and the one who lowers, side by side: nobody goes on with a target
/// that is among the first to go.
#[test]
fn a_user_never_goes_on_while_it_is_away() {
    at(1, || {
        let cold = Cold::new();
        let here = AtomicBool::new(true);
        let stop = AtomicBool::new(false);
        cold.start(true);
        cold.note(true);
        std::thread::scope(|scope| {
            for _ in 0..3 {
                scope.spawn(|| {
                    while !stop.load(SeqCst) {
                        // As `used`, with a card of our own.
                        cold.note(true);
                        if cold.away.load(SeqCst) {
                            let _moves = MOVES.lock().unwrap();
                            here.store(true, SeqCst);
                            cold.away.store(false, SeqCst);
                        }
                        // It rests only after so long without a use, so it is
                        // here for as long as the clock stands still.
                        let now = now();
                        let there = here.load(SeqCst);
                        assert!(there || cold.used.load(SeqCst) != now || NOW.load(SeqCst) != now, "used while it was away");
                    }
                });
            }
            for round in 1..20_000u64 {
                tick(round * (REST_MS + 1));
                let _moves = MOVES.lock().unwrap();
                cold.send(now(), || {
                    here.store(false, SeqCst);
                    true
                });
            }
            stop.store(true, SeqCst);
        });
    });
}

#[test]
fn only_a_clear_no_turns_it_off() {
    assert!([Some("0"), Some(" off "), Some("FALSE"), Some("no")].into_iter().all(asked_off));
    assert!(![None, Some(""), Some("1"), Some("on")].into_iter().any(asked_off));
}
