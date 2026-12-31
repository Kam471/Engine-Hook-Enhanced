//! The count over real files, without a device.

use std::time::{Duration, Instant};

use enginehook_cache::pipeline_logs::{Answer, Driver, Writer};

use super::*;

#[test]
fn what_was_compiled_in_play_is_prepared_once() {
    let dir = tempfile::tempdir().unwrap();
    let driver = Driver { card: "card".into(), version: 1, generation: "00000000".into() };
    let beside = dir.path().join("card-aaaaaaaaaaaaaaaa.walked");
    let told = |keys: std::ops::Range<u128>, answer: Answer| {
        let (writer, _) = Writer::open(dir.path(), Some(&driver)).unwrap();
        keys.for_each(|key| writer.prepared(key, answer.clone()));
        writer.flush_until(Instant::now() + Duration::from_secs(10)).unwrap();
        drop(writer);
        Prepared::read(dir.path(), &driver).unwrap()
    };
    let few = u128::from(FEW);
    assert_eq!(due(&beside, &told(0..few, Answer::MadeInPlay)), None, "a few are the driver's own");
    assert_eq!(due(&beside, &told(0..100, Answer::MadeInPlay)), Some(100));
    // The walk made all but 30 of them.
    let walked = told(0..70, Answer::Made);
    assert_eq!(due(&beside, &walked), Some(30));
    settle(&beside, &walked).unwrap();
    assert_eq!(due(&beside, &walked), None, "not at every start");
    assert_eq!(due(&beside, &told(200..201 + few, Answer::MadeInPlay)), Some(FEW + 1), "the next session's");
}
