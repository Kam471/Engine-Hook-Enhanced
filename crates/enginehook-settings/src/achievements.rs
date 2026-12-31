//! The game's achievements: the number the title reports each by, its name, what
//! to do for it, its grade, its score, and whether it is one of the hidden ones.
//! The title's own data hold none of this: where it comes from is told in
//! `docs/achievements.md`.

use std::collections::BTreeMap;

use enginehook_text::{Text, t};

pub mod pictures;

use pictures::Picture;

/// How much one is worth, from the most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    Platinum,
    Gold,
    Silver,
    Bronze,
}

impl Grade {
    pub const ALL: [Grade; 4] = [Grade::Platinum, Grade::Gold, Grade::Silver, Grade::Bronze];

    pub fn label(self) -> Text {
        match self {
            Grade::Platinum => t::ACHIEVEMENT_GRADE_PLATINUM,
            Grade::Gold => t::ACHIEVEMENT_GRADE_GOLD,
            Grade::Silver => t::ACHIEVEMENT_GRADE_SILVER,
            Grade::Bronze => t::ACHIEVEMENT_GRADE_BRONZE,
        }
    }

    /// The colour of its medal, `0xRRGGBB`.
    pub const fn colour(self) -> u32 {
        match self {
            Grade::Platinum => 0x8F_DC_E6,
            Grade::Gold => 0xE9_C1_4E,
            Grade::Silver => 0xC2_CA_D6,
            Grade::Bronze => 0xCB_8B_5C,
        }
    }

    /// The dots on its medal: one more for each grade, so that the colour is
    /// not all that tells them apart.
    const fn dots(self) -> &'static [(i32, i32)] {
        match self {
            Grade::Bronze => &[(7, 9)],
            Grade::Silver => &[(4, 9), (10, 9)],
            Grade::Gold => &[(7, 6), (4, 11), (10, 11)],
            Grade::Platinum => &[(7, 5), (3, 9), (11, 9), (7, 13)],
        }
    }

    /// Its medal, from the back to the front, on a square of [`MEDAL`] units:
    /// a ribbon, a disc and the dots.
    pub fn medal(self) -> impl Iterator<Item = Piece> {
        let ribbon = [4, 10].map(|x| Piece { x, y: 0, w: 4, h: 8, radius: 0, part: Part::Ribbon });
        let disc = Piece { x: 2, y: 4, w: 14, h: 14, radius: 7, part: Part::Disc };
        let dots = self.dots().iter().map(|&(x, y)| Piece { x, y, w: 4, h: 4, radius: 2, part: Part::Dot });
        ribbon.into_iter().chain([disc]).chain(dots)
    }
}

/// The side of the square a medal is drawn on.
pub const MEDAL: i32 = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Ribbon,
    Disc,
    Dot,
}

/// A filled box with round corners, of a medal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub radius: i32,
    pub part: Part,
}

#[derive(Clone, Copy, Debug)]
pub struct Achievement {
    pub id: u32,
    pub grade: Grade,
    /// What it adds to the score of 1000; the one for all the others adds nothing.
    pub score: u32,
    /// The platforms say only that it exists until it is unlocked: its name or
    /// what to do tells some of the story.
    pub hidden: bool,
    /// The game's own name for it.
    pub name: Text,
    /// What to do, in our words.
    pub about: Text,
}

impl Achievement {
    /// Whether neither its name nor what to do may be shown; `shown`: the
    /// player wants to see the hidden ones too
    /// ([`crate::model::Settings::show_hidden_achievements`]).
    pub const fn covered(&self, unlocked: bool, shown: bool) -> bool {
        self.hidden && !unlocked && !shown
    }

    /// The picture to show of it.
    pub const fn picture(&self, covered: bool) -> Picture {
        if covered { Picture::Covered } else { Picture::Of(self.id) }
    }
}

/// How far one of them is on this PC.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Standing {
    pub percent: u8,
    /// The day it was unlocked, as it is shown.
    pub unlocked: Option<String>,
    /// The loaded save had it already.
    pub found: bool,
}

/// Those that went on, by number.
pub type Standings = BTreeMap<u32, Standing>;

/// How many of `standings` are unlocked, and their score.
pub fn total(standings: &Standings) -> (usize, u32) {
    let has = ALL.iter().filter(|a| standings.get(&a.id).is_some_and(|s| s.unlocked.is_some()));
    has.fold((0, 0), |(count, score), a| (count + 1, score + a.score))
}

const PLATINUM: Grade = Grade::Platinum;
const GOLD: Grade = Grade::Gold;
const SILVER: Grade = Grade::Silver;
const BRONZE: Grade = Grade::Bronze;
const HIDDEN: bool = true;
const OPEN: bool = false;

const fn of(id: u32, grade: Grade, score: u32, hidden: bool, name: Text, about: Text) -> Achievement {
    Achievement { id, grade, score, hidden, name, about }
}

/// The one for all the others.
pub const LAST: u32 = 1000;

/// All of them, the one for all the others first, as the platforms list them.
pub const ALL: [Achievement; 55] = [
    of(1000, PLATINUM, 0, OPEN, t::ACHIEVEMENT_1000, t::ACHIEVEMENT_1000_ABOUT),
    of(1, BRONZE, 5, HIDDEN, t::ACHIEVEMENT_1, t::ACHIEVEMENT_1_ABOUT),
    of(2, BRONZE, 20, HIDDEN, t::ACHIEVEMENT_2, t::ACHIEVEMENT_2_ABOUT),
    of(3, BRONZE, 20, HIDDEN, t::ACHIEVEMENT_3, t::ACHIEVEMENT_3_ABOUT),
    of(4, BRONZE, 20, HIDDEN, t::ACHIEVEMENT_4, t::ACHIEVEMENT_4_ABOUT),
    of(5, BRONZE, 20, HIDDEN, t::ACHIEVEMENT_5, t::ACHIEVEMENT_5_ABOUT),
    of(6, GOLD, 50, HIDDEN, t::ACHIEVEMENT_6, t::ACHIEVEMENT_6_ABOUT),
    of(7, BRONZE, 10, HIDDEN, t::ACHIEVEMENT_7, t::ACHIEVEMENT_7_ABOUT),
    of(8, BRONZE, 25, HIDDEN, t::ACHIEVEMENT_8, t::ACHIEVEMENT_8_ABOUT),
    of(9, BRONZE, 15, HIDDEN, t::ACHIEVEMENT_9, t::ACHIEVEMENT_9_ABOUT),
    of(10, BRONZE, 15, HIDDEN, t::ACHIEVEMENT_10, t::ACHIEVEMENT_10_ABOUT),
    of(11, BRONZE, 25, HIDDEN, t::ACHIEVEMENT_11, t::ACHIEVEMENT_11_ABOUT),
    of(12, BRONZE, 25, HIDDEN, t::ACHIEVEMENT_12, t::ACHIEVEMENT_12_ABOUT),
    of(13, GOLD, 100, OPEN, t::ACHIEVEMENT_13, t::ACHIEVEMENT_13_ABOUT),
    of(14, SILVER, 40, OPEN, t::ACHIEVEMENT_14, t::ACHIEVEMENT_14_ABOUT),
    of(15, BRONZE, 20, OPEN, t::ACHIEVEMENT_15, t::ACHIEVEMENT_15_ABOUT),
    of(16, SILVER, 40, OPEN, t::ACHIEVEMENT_16, t::ACHIEVEMENT_16_ABOUT),
    of(17, BRONZE, 15, OPEN, t::ACHIEVEMENT_17, t::ACHIEVEMENT_17_ABOUT),
    of(18, BRONZE, 20, OPEN, t::ACHIEVEMENT_18, t::ACHIEVEMENT_18_ABOUT),
    of(19, BRONZE, 10, OPEN, t::ACHIEVEMENT_19, t::ACHIEVEMENT_19_ABOUT),
    of(20, BRONZE, 10, OPEN, t::ACHIEVEMENT_20, t::ACHIEVEMENT_20_ABOUT),
    of(21, BRONZE, 15, HIDDEN, t::ACHIEVEMENT_21, t::ACHIEVEMENT_21_ABOUT),
    of(22, BRONZE, 15, HIDDEN, t::ACHIEVEMENT_22, t::ACHIEVEMENT_22_ABOUT),
    of(23, BRONZE, 15, HIDDEN, t::ACHIEVEMENT_23, t::ACHIEVEMENT_23_ABOUT),
    of(24, SILVER, 30, OPEN, t::ACHIEVEMENT_24, t::ACHIEVEMENT_24_ABOUT),
    of(25, BRONZE, 20, HIDDEN, t::ACHIEVEMENT_25, t::ACHIEVEMENT_25_ABOUT),
    of(26, BRONZE, 15, HIDDEN, t::ACHIEVEMENT_26, t::ACHIEVEMENT_26_ABOUT),
    of(27, BRONZE, 10, OPEN, t::ACHIEVEMENT_27, t::ACHIEVEMENT_27_ABOUT),
    of(28, BRONZE, 15, HIDDEN, t::ACHIEVEMENT_28, t::ACHIEVEMENT_28_ABOUT),
    of(29, SILVER, 30, OPEN, t::ACHIEVEMENT_29, t::ACHIEVEMENT_29_ABOUT),
    of(30, SILVER, 30, OPEN, t::ACHIEVEMENT_30, t::ACHIEVEMENT_30_ABOUT),
    of(31, BRONZE, 5, OPEN, t::ACHIEVEMENT_31, t::ACHIEVEMENT_31_ABOUT),
    of(32, BRONZE, 20, OPEN, t::ACHIEVEMENT_32, t::ACHIEVEMENT_32_ABOUT),
    of(33, BRONZE, 20, OPEN, t::ACHIEVEMENT_33, t::ACHIEVEMENT_33_ABOUT),
    of(34, BRONZE, 20, OPEN, t::ACHIEVEMENT_34, t::ACHIEVEMENT_34_ABOUT),
    of(35, BRONZE, 10, OPEN, t::ACHIEVEMENT_35, t::ACHIEVEMENT_35_ABOUT),
    of(36, BRONZE, 10, HIDDEN, t::ACHIEVEMENT_36, t::ACHIEVEMENT_36_ABOUT),
    of(37, BRONZE, 10, HIDDEN, t::ACHIEVEMENT_37, t::ACHIEVEMENT_37_ABOUT),
    of(38, BRONZE, 10, OPEN, t::ACHIEVEMENT_38, t::ACHIEVEMENT_38_ABOUT),
    of(39, SILVER, 40, OPEN, t::ACHIEVEMENT_39, t::ACHIEVEMENT_39_ABOUT),
    of(40, BRONZE, 10, OPEN, t::ACHIEVEMENT_40, t::ACHIEVEMENT_40_ABOUT),
    of(41, BRONZE, 20, OPEN, t::ACHIEVEMENT_41, t::ACHIEVEMENT_41_ABOUT),
    of(42, BRONZE, 20, OPEN, t::ACHIEVEMENT_42, t::ACHIEVEMENT_42_ABOUT),
    of(43, BRONZE, 5, HIDDEN, t::ACHIEVEMENT_43, t::ACHIEVEMENT_43_ABOUT),
    of(44, BRONZE, 5, HIDDEN, t::ACHIEVEMENT_44, t::ACHIEVEMENT_44_ABOUT),
    of(45, BRONZE, 5, HIDDEN, t::ACHIEVEMENT_45, t::ACHIEVEMENT_45_ABOUT),
    of(46, BRONZE, 5, HIDDEN, t::ACHIEVEMENT_46, t::ACHIEVEMENT_46_ABOUT),
    of(47, BRONZE, 5, HIDDEN, t::ACHIEVEMENT_47, t::ACHIEVEMENT_47_ABOUT),
    of(48, BRONZE, 5, HIDDEN, t::ACHIEVEMENT_48, t::ACHIEVEMENT_48_ABOUT),
    of(49, BRONZE, 5, HIDDEN, t::ACHIEVEMENT_49, t::ACHIEVEMENT_49_ABOUT),
    of(50, BRONZE, 5, HIDDEN, t::ACHIEVEMENT_50, t::ACHIEVEMENT_50_ABOUT),
    of(51, BRONZE, 20, OPEN, t::ACHIEVEMENT_51, t::ACHIEVEMENT_51_ABOUT),
    of(52, BRONZE, 15, OPEN, t::ACHIEVEMENT_52, t::ACHIEVEMENT_52_ABOUT),
    of(53, BRONZE, 15, OPEN, t::ACHIEVEMENT_53, t::ACHIEVEMENT_53_ABOUT),
    of(54, BRONZE, 15, OPEN, t::ACHIEVEMENT_54, t::ACHIEVEMENT_54_ABOUT),
];

/// The score of all of them together.
pub const SCORE: u32 = 1000;

/// The achievement the title reports as `id`.
pub fn by_id(id: u32) -> Option<&'static Achievement> {
    const TABLE: &[Achievement; 55] = &ALL;
    let at = if id == LAST { 0 } else { id as usize };
    TABLE.get(at).filter(|a| a.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_number_has_its_own_name() {
        assert_eq!(ALL.map(|a| a.id).to_vec(), std::iter::once(LAST).chain(1..=54).collect::<Vec<_>>());
        for a in &ALL {
            assert_eq!(by_id(a.id).map(|found| found.name), Some(a.name));
            assert_eq!(a.name.name(), format!("achievement-{}", a.id));
            assert_eq!(a.about.name(), format!("achievement-{}-about", a.id));
            assert_eq!(ALL.iter().filter(|b| b.name.english() == a.name.english()).count(), 1, "{}", a.name.english());
        }
        for id in [0, 55, 999, 1001, u32::MAX] {
            assert!(by_id(id).is_none(), "{id}");
        }
    }

    #[test]
    fn every_language_has_every_name_and_what_to_do() {
        use enginehook_text::{Lang, check_file};
        for lang in Lang::ALL.into_iter().skip(1) {
            let (_, missing) = check_file(enginehook_text::built_in(lang), lang);
            let ours: Vec<_> = missing.iter().filter(|name| name.contains("achievement")).collect();
            assert!(ours.is_empty(), "{}: {ours:?}", lang.code());
            for a in &ALL {
                let twins = ALL.iter().filter(|b| b.name.of(lang) == a.name.of(lang)).count();
                assert_eq!(twins, 1, "{}: two are called {}", lang.code(), a.name.of(lang));
            }
        }
    }

    #[test]
    fn the_grades_and_the_score_are_the_platforms() {
        let of = |grade| ALL.iter().filter(|a| a.grade == grade).count();
        assert_eq!(Grade::ALL.map(of), [1, 2, 6, 46]);
        assert_eq!(ALL.iter().map(|a| a.score).sum::<u32>(), SCORE);
        assert_eq!(ALL.iter().filter(|a| a.hidden).count(), 28);
        assert!(ALL.iter().all(|a| (a.score == 0) == (a.id == LAST) && (a.grade == Grade::Platinum) == (a.id == LAST)));
    }

    #[test]
    fn a_hidden_one_is_covered_until_it_is_unlocked_or_shown() {
        let (hidden, open) = (by_id(1).unwrap(), by_id(13).unwrap());
        assert!(hidden.covered(false, false));
        assert!(!hidden.covered(true, false) && !hidden.covered(false, true) && !open.covered(false, false));
    }

    #[test]
    fn every_medal_is_its_own_and_stays_on_its_square() {
        for grade in Grade::ALL {
            let pieces: Vec<Piece> = grade.medal().collect();
            assert!(pieces.iter().all(|p| p.x >= 0 && p.y >= 0 && p.x + p.w <= MEDAL && p.y + p.h <= MEDAL && 2 * p.radius <= p.w.min(p.h)), "{grade:?}");
            assert_eq!(Grade::ALL.iter().filter(|other| other.medal().count() == pieces.len()).count(), 1, "{grade:?}");
        }
    }
}
