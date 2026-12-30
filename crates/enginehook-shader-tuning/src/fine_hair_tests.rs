//! The two forms as the title's programs have them, run before and after.

use crate::build::Build;
use crate::fine_hair::{narrow, spare_near};
use crate::run::{Memory, Shaded, shade};
use enginehook_decompiler::clean::{check::check, *};

const F: Ty = Ty::F32;

fn plain(name: &str) -> Parameter {
    let ty = Ty { scalar: Scalar::F32, width: 4 };
    let place = Some(Place { row: u8::from(name == "C"), column: 0 });
    Parameter { semantic: Semantic::Named(name.into()), index: 0, ty, interpolation: if name == "A" { Interpolation::None } else { Interpolation::Flat }, place }
}

fn given(b: &mut Build, n: u8, part: u8) -> Value {
    b.input(Input::Parameter { number: n, part }, F)
}

#[derive(Clone, Copy, PartialEq)]
enum Other {
    Nothing,
    /// The ribbon takes its width four times.
    Four,
    /// How much of the strand is there goes elsewhere too.
    Twice,
}

/// A ribbon of the width `max(own, min(0.01, max(1e-6, given)))`.
fn ribbon(other: Other) -> Clean {
    let mut b = Build::new([1; 3]);
    b.p.stage = Stage::Vertex;
    b.p.interface = Interface { inputs: vec![plain("A")], outputs: vec![plain("B"), plain("C")], ..Interface::default() };
    let [own, given_least, share] = [0, 1, 2].map(|part| given(&mut b, 0, part));
    let [tiny, most, one, two, three] = [1e-6, 0.01, 1.0, 2.0, 3.0].map(|k| b.f32(k));
    let least = b.make(Op::FloatMax, F, &[tiny, given_least]);
    let least = b.make(Op::FloatMin, F, &[most, least]);
    let wide = b.make(Op::FloatMax, F, &[own, least]);
    let full = b.make(Op::Reciprocal, F, &[least]);
    let sides = [one, two, three].map(|k| b.make(Op::FloatMulZero, F, &[k, wide]));
    // Made behind the ribbon, as in the title's.
    let more = b.make(Op::Fused, F, &[share, two, one]);
    let there = b.make(Op::FloatMulZero, F, &[own, full]);
    let there = b.make(Op::Saturate, F, &[there]);
    let there = b.make(Op::FloatMulZero, F, &[more, there]);
    let there = b.make(Op::Saturate, F, &[there]);
    let last = if other == Other::Four { b.make(Op::FloatMul, F, &[two, wide]) } else { one };
    let of = Ty { scalar: Scalar::F32, width: 4 };
    let ribbon = b.make(Op::Vector, of, &[sides[0], sides[1], sides[2], last]);
    b.write(Op::Output(0), &[ribbon]);
    b.write(Op::Output(1), &[there]);
    if other == Other::Twice {
        b.make(Op::FloatAdd, F, &[there, one]);
    }
    b.finish()
}

/// The ribbon's width and how much of it is there.
fn drawn(p: &Clean, own: f32, least: f32, share: f32) -> [f32; 2] {
    let inputs = vec![vec![[own.to_bits(), least.to_bits(), share.to_bits(), 0]]];
    let out = shade(p, 1, Shaded { inputs, ..Shaded::default() }, &mut Memory::default()).unwrap().outputs;
    let part = |n: usize, k: usize| f32::from_bits(out[n][0][k]);
    assert!((part(0, 1) - 2.0 * part(0, 0)).abs() < 1e-9 && (part(0, 2) - 3.0 * part(0, 0)).abs() < 1e-9);
    [part(0, 0), part(1, 0)]
}

#[test]
fn a_strand_is_half_as_wide_at_the_least_and_covers_what_it_did() {
    let before = ribbon(Other::Nothing);
    let mut after = before.clone();
    assert!(narrow(&mut after));
    check(&after).unwrap();
    // The two pixels are 1 mm here.
    let least = 0.001;
    let mut thinner = 0;
    for own in [0.0, 1e-5, 1e-4, 3e-4, 5e-4, 7e-4, 1e-3, 2e-3, 8e-3] {
        for share in [0.0, 0.2, 1.0] {
            let [was, there] = drawn(&before, own, least, share);
            let [is, now] = drawn(&after, own, least, share);
            assert!((was * there - is * now).abs() < 1e-8, "as dense as before: {own} {share}");
            assert!((least * 0.5 - 1e-9..=was + 1e-9).contains(&is) && (0.0..=1.0001).contains(&now), "{own} {share}: {is} {now}");
            thinner += u32::from(is < was);
        }
        if own >= least {
            assert_eq!(drawn(&before, own, least, 0.0), drawn(&after, own, least, 0.0).map(|x| (x * 1e7).round() / 1e7), "a wide one stays");
        }
    }
    assert!(thinner >= 12, "{thinner}");
}

#[test]
fn strands_of_another_form_are_left_alone() {
    for other in [Other::Four, Other::Twice] {
        let before = ribbon(other);
        let mut after = before.clone();
        assert!(!narrow(&mut after));
        assert_eq!(before, after);
    }
}

/// The blur's two choices: how wide, and whether at all. `asks` false: it does
/// not ask whether enough is left.
fn blur(asks: bool) -> Clean {
    let mut b = Build::new([1; 3]);
    b.p.stage = Stage::Vertex;
    b.p.interface = Interface { inputs: vec![plain("A")], outputs: vec![plain("B")], ..Interface::default() };
    let [depth, slope, tall] = [0, 1, 2].map(|part| given(&mut b, 0, part));
    let [tiny, part, from, to, fall, zero] = [1e-6, 0.0002, 1.0, -0.5, -0.7213475, 0.0].map(|k| b.f32(k));
    let slope = b.make(Op::FloatAbs, F, &[slope]);
    let far = b.make(Op::FloatMulZero, F, &[slope, depth]);
    let least = b.make(Op::FloatMax, F, &[tiny, far]);
    let over = b.make(Op::Reciprocal, F, &[least]);
    let k = b.make(Op::FloatMulZero, F, &[part, tall]);
    let way = b.make(Op::FloatMulZero, F, &[k, over]);
    let way = b.make(Op::Saturate, F, &[way]);
    let wide = b.make(Op::Fused, F, &[way, to, from]);
    let square = b.make(Op::FloatMulZero, F, &[wide, wide]);
    let square = b.make(Op::FloatMax, F, &[tiny, square]);
    let over = b.make(Op::Reciprocal, F, &[square]);
    let much = b.make(Op::FloatMulZero, F, &[fall, over]);
    let much = b.make(Op::FloatMulZero, F, &[much, zero]);
    let much = b.make(Op::Exp2, F, &[much]);
    let done = b.join(zero);
    let line = if asks { tiny } else { part };
    let when = b.make(Op::Compare(Compare::FloatLe), Ty::BOOL, &[line, much]);
    b.choose(when, |b| b.line(Stmt::Set(done, square)), |_| {});
    let done = b.read(done);
    b.write(Op::Output(0), &[done]);
    b.finish()
}

/// The square of the blur's spread for hair drawn `large` pixels to a metre; 0:
/// no blur.
fn spread(p: &Clean, large: f32) -> f32 {
    let tall = 1440.0;
    let depth = tall * 0.5 / large / 0.4;
    let inputs = vec![vec![[depth.to_bits(), (-0.4f32).to_bits(), tall.to_bits(), 0]]];
    let out = shade(p, 1, Shaded { inputs, ..Shaded::default() }, &mut Memory::default()).unwrap().outputs;
    f32::from_bits(out[0][0][0])
}

#[test]
fn near_hair_has_no_blur_and_far_hair_half_a_pixel() {
    let before = blur(true);
    let mut after = before.clone();
    assert!(spare_near(&mut after));
    check(&after).unwrap();
    for large in [425.0, 600.0, 5000.0] {
        assert!(spread(&before, large) > 0.2, "the title's");
        assert_eq!(spread(&after, large), 0.0, "{large}");
    }
    for large in [235.0, 60.0, 2.0] {
        assert!((spread(&after, large) - 0.25).abs() < 1e-5, "{large}");
    }
    // LarpSandwich's curve between the two.
    for large in (245..415).step_by(10).map(|l| l as f32) {
        let way = (420.0 - large) / 180.0;
        let wide = way * way * (3.0 - 2.0 * way) * 0.5;
        assert!((spread(&after, large) - (wide * wide).max(1e-6)).abs() < 1e-4, "{large}");
    }
}

#[test]
fn a_blur_of_another_form_is_left_alone() {
    let before = blur(false);
    let mut after = before.clone();
    assert!(!spare_near(&mut after));
    assert_eq!(before, after);
}
