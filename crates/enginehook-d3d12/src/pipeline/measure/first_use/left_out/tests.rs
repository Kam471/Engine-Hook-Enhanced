//! The times of a draw left out, and its table.

use super::*;

fn book() -> Book {
    let mut book = Book::default();
    let create = |host, entry, program, front| Create { host, entry, program, front, shape: Shape::Mesh, name: host as u128, ..Create::default() };
    for note in [
        Note::Placement(Placement { at: 1_000, effect: 7, programs: vec![0x10], in_play: true }),
        Note::Placement(Placement { at: 2_000, effect: 8, programs: vec![0x10], in_play: true }),
        Note::Create(create(1, 0xA0, 0x10, 0xAA)),
        // Another of the same program, asked for ahead.
        Note::Create(create(2, 0xD0, 0x10, 0xBB)),
        // The same pipeline for another entry and program.
        Note::Create(create(1, 0xB0, 0x20, 0xAA)),
    ] {
        book.add(note);
    }
    book
}

#[test]
fn the_wait_is_the_create_or_what_is_left_of_it() {
    let mut rows = Rows::default();
    // Not begun: two draws in two frames, then the job.
    rows.skip(1, 10_000, 5, true);
    rows.skip(1, 12_000, 6, true);
    rows.ended(1, Some(13_000), 13_400);
    // It ran already.
    rows.skip(2, 20_000, 7, true);
    rows.ended(2, Some(19_000), 20_300);
    // It ended before the row was there: when it began comes after.
    rows.skip(3, 30_000, 8, true);
    rows.ended(3, None, 30_001);
    rows.ended(3, Some(29_000), 30_050);
    rows.skip(4, 40_000, 9, false);
    // Nobody left a draw of this one out.
    rows.ended(5, Some(1), 2);
    let rows = rows.sorted();
    assert_eq!(rows.iter().map(|r| (r.entry, r.draws, r.frame, r.last_frame)).collect::<Vec<_>>(), [(1, 2, 5, 6), (2, 1, 7, 7), (3, 1, 8, 8), (4, 1, 9, 9)]);
    assert_eq!(rows.iter().map(LeftOut::wait).collect::<Vec<_>>(), [Some(400), Some(300), Some(1), None]);
}

#[test]
fn a_change_is_told_once() {
    let mut rows = Rows::default();
    rows.ended(1, Some(1), 2);
    assert!(!rows.changed, "no draw of it was left out");
    rows.skip(1, 1, 1, true);
    assert!(std::mem::take(&mut rows.changed) && !rows.changed);
}

#[test]
fn the_table_names_the_pipeline_of_each_entry() {
    let mut rows = Rows::default();
    rows.skip(0xA0, 5_000, 3, true);
    rows.ended(0xA0, Some(6_000), 6_100);
    rows.skip(0xB0, 5_500, 3, true);
    rows.ended(0xB0, Some(5_000), 5_600);
    // Its create never ended.
    rows.skip(0xC0, 6_000, 3, true);
    let mut book = book();
    let table_of = |book: &Book| table(book, &rows.sorted());
    let text = table_of(&book);
    let lines: Vec<Vec<&str>> = text.lines().map(|line| line.split('\t').collect()).collect();
    assert_eq!(lines.len(), 4);
    assert!(lines.iter().all(|line| line.len() == lines[0].len()), "{text}");
    let cell = |row: usize, name: &str| lines[row][lines[0].iter().position(|column| *column == name).unwrap()];
    let times = |row| ["began_after_ms", "create_ms", "ready_after_ms", "wait_ms"].map(|name| cell(row, name));
    assert_eq!(times(1), ["1.000", "0.100", "1.100", "0.100"]);
    assert_eq!(times(2), ["-0.500", "0.600", "0.100", "0.100"]);
    assert_eq!(times(3), [""; 4]);
    let who = |row| ["kind", "front", "effect", "placed_before_ms", "program_before", "seen_before"].map(|name| cell(row, name));
    assert_eq!(who(1), ["mesh", "00000000000000aa", "00000007", "4.000", "2", "0"]);
    // A shared pipeline is named for either entry; no placement names this program.
    assert_eq!(who(2), ["mesh", "00000000000000aa", "", "", "1", "0"]);
    assert_eq!(who(3), ["unknown", "0000000000000000", "", "", "0", "unknown"]);
    book.seen.insert(1);
    assert!(table_of(&book).lines().nth(1).unwrap().contains("\t4.000\t2\t1\t"));
}
