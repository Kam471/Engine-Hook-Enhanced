//! The three comparisons as the title's programs have them, added up before and after.

use std::collections::BTreeMap;

use crate::build::{Build, whole};
use crate::steady_sun::even;
use enginehook_decompiler::clean::{check::check, *};

const F: Ty = Ty::F32;

#[derive(Clone, Copy, PartialEq)]
enum Other {
    Nothing,
    /// One of the comparisons is used elsewhere too.
    Used,
    /// The three do not lie round one place.
    Apart,
    /// The depth has no noise.
    Quiet,
    /// One of the two places alone.
    One,
}

/// What a program is given: a texel's sides, the place, the depth, the slope and the noise.
const GIVEN: usize = 7;

/// Two pixels' comparisons, and the given values. The sums are the last lines of the places.
fn mask(other: Other) -> (Clean, [Value; GIVEN], Vec<Value>) {
    let mut b = Build::new([1; 3]);
    let map = b.resource(Class::Read, Shape::Texture2D { array: false, samples: false }, Bound::Root { slot: 0 });
    let sampler = b.resource(Class::Sampler, Shape::Sampler { compares: true }, Bound::Root { slot: 1 });
    let to = whole(b.resource(Class::Write, Shape::Bytes, Bound::Root { slot: 63 }));
    let given: [Value; GIVEN] = std::array::from_fn(|n| b.input(Input::RootConstant { slot: 2, word: n as u8 }, F));
    given.iter().for_each(|v| b.p.values[v.0 as usize].uniform = true);
    let [wide, high, x, y, rest, slope, count] = given;
    let [half, quarter, less, two, seven] = [0.5, 0.25, -0.125, 2.0, 7.0].map(|k| b.f32(k));
    let noise = b.make(Op::Fraction, F, &[count]);
    let [sin, cos] = [Op::SinTurns, Op::CosTurns].map(|op| b.make(op, F, &[noise]));
    let mut sums = vec![];
    for n in 0..if other == Other::One { 1 } else { 2 } {
        let more = b.make(Op::FloatAdd, F, &[seven, noise]);
        let by = b.join(more);
        b.line(Stmt::Set(by, if other == Other::Quiet { half } else { noise }));
        let by = b.read(by);
        let down = b.make(Op::FloatNeg, F, &[slope]);
        let depth = b.make(Op::Fused, F, &[down, by, rest]);
        let ways = [(Op::FloatAdd, sin, sin, half, cos), (Op::FloatNeg, cos, cos, quarter, sin), (Op::FloatMulZero, half, sin, less, cos)];
        let looks = ways.map(|(op, a, b_, k, of)| {
            let along = b.make(op, F, &[a, b_][..if op == Op::FloatNeg { 1 } else { 2 }]);
            let down = b.make(Op::FloatMulZero, F, &[k, of]);
            let u = b.make(Op::Fused, F, &[wide, along, if other == Other::Apart && k == less { two } else { x }]);
            let v = b.make(Op::Fused, F, &[high, down, y]);
            let how = Sampling { sampler: whole(sampler), level: Level::Zero, against: Some(depth), offset: [None; 3], least: None };
            let look = b.access(Some(whole(map)), Address::Texel([Some(u), Some(v), None, None]), What::Sample { mask: 1, how }, F);
            b.line(Stmt::Let(look));
            look
        });
        let sum = b.make(Op::FloatAdd, F, &[looks[0], looks[1]]);
        let sum = b.make(Op::FloatAdd, F, &[looks[2], sum]);
        let at = Address::Bytes(Offset { value: None, fixed: 8 * n });
        b.store(to, at, sum);
        if other == Other::Used {
            b.store(to, Address::Bytes(Offset { value: None, fixed: 8 * n + 4 }), looks[1]);
        }
        sums.push(sum);
    }
    (b.finish(), given, sums)
}

/// Works out `v` from what is given; `lit(x, y, depth)` answers a comparison.
fn value(p: &Clean, v: Value, given: &BTreeMap<Value, f32>, lit: &mut dyn FnMut(f32, f32, f32) -> f32) -> f32 {
    if let Some(x) = given.get(&v) {
        return *x;
    }
    let d = *p.def(v);
    if let Op::Access(id) = d.op {
        let a = *p.access(id);
        let (Address::Texel([Some(x), Some(y), ..]), Some(depth)) = (a.at, a.sampling().and_then(|how| how.against)) else { panic!("no comparison") };
        let [x, y, depth] = [x, y, depth].map(|v| value(p, v, given, lit));
        return lit(x, y, depth);
    }
    if let Op::Join(join) = d.op {
        // (The last that is set, as the lines stand.)
        let last = p.bodies.iter().flatten().filter_map(|s| match *s {
            Stmt::Set(j, v) if j == join => Some(v),
            _ => None,
        });
        return value(p, last.last().unwrap(), given, lit);
    }
    let args = d.args.iter().take_while(|a| **a != Value::NONE);
    let a: Vec<f32> = args.map(|a| value(p, *a, given, lit)).collect();
    match d.op {
        Op::Constant(bits) => f32::from_bits(bits),
        Op::FloatAdd => a[0] + a[1],
        Op::FloatMulZero => a[0] * a[1],
        Op::Fused => a[0].mul_add(a[1], a[2]),
        Op::FloatNeg => -a[0],
        Op::Reciprocal => 1.0 / a[0],
        Op::Floor => a[0].floor(),
        Op::Fraction => a[0] - a[0].floor(),
        Op::SinTurns => (a[0] * std::f32::consts::TAU).sin(),
        Op::CosTurns => (a[0] * std::f32::consts::TAU).cos(),
        op => panic!("{op:?}"),
    }
}

/// A map of 64 texels a side, four of them above each other: the card's filter over
/// four answers.
fn filtered(open: impl Fn(i32, i32) -> bool, x: f32, y: f32) -> f32 {
    let (x, y) = (x * 64.0 - 0.5, y * 256.0 - 0.5);
    let (left, top) = (x.floor(), y.floor());
    let one = |dx: i32, dy: i32| f32::from(u8::from(open(left as i32 + dx, top as i32 + dy)));
    let row = |dy: i32| one(0, dy) * (1.0 - x + left) + one(1, dy) * (x - left);
    row(0) * (1.0 - y + top) + row(1) * (y - top)
}

fn sum(p: &Clean, given: &[Value; GIVEN], sum: Value, at: [f32; 2], noise: f32, open: impl Fn(i32, i32) -> bool) -> f32 {
    let numbers = [1.0 / 64.0, 1.0 / 64.0, at[0] / 64.0, at[1] / 256.0, 0.5, 0.01, noise];
    let given = given.iter().copied().zip(numbers).collect();
    value(p, sum, &given, &mut |x, y, _| filtered(&open, x, y))
}

#[test]
fn an_edge_is_the_same_whatever_the_noise_and_lies_where_it_was() {
    let (before, given, sums) = mask(Other::Nothing);
    let mut after = before.clone();
    assert!(even(&mut after));
    check(&after).unwrap();
    let edge = |x: i32, _: i32| x >= 32;
    for &of in &sums {
        let mut last = 0.0;
        for step in 0..=80 {
            let at = [28.0 + step as f32 * 0.1, 130.3];
            let all: Vec<f32> = (0..16).map(|n| sum(&after, &given, of, at, n as f32 / 16.0, edge)).collect();
            assert!(all.iter().all(|x| x.to_bits() == all[0].to_bits()), "{all:?}");
            assert!(all[0] >= last - 1e-5 && (-1e-5..=3.0001).contains(&all[0]), "it rises: {step} {}", all[0]);
            last = all[0];
            // What the title's three say in the middle of all noise.
            let was = (0..256).map(|n| sum(&before, &given, of, at, n as f32 / 256.0, edge)).sum::<f32>() / 256.0;
            assert!((was - all[0]).abs() < 0.3, "{at:?}: {was} {}", all[0]);
        }
        assert_eq!(sum(&after, &given, of, [20.0, 130.0], 0.3, edge), 0.0);
        assert!((sum(&after, &given, of, [32.0, 130.0], 0.3, edge) - 1.5).abs() < 1e-4, "half in the middle");
        assert!((sum(&after, &given, of, [40.0, 130.0], 0.3, edge) - 3.0).abs() < 1e-4);
    }
}

/// Every texel counts by how near it is, the same on both sides and in both ways.
#[test]
fn nine_looks_are_five_by_five_texels_and_no_more() {
    let (mut p, given, sums) = mask(Other::Nothing);
    assert!(even(&mut p));
    for [fx, fy] in [[0.5, 0.5], [0.0, 0.25], [0.99, 0.6]] {
        let at = [20.0 + fx, 40.0 + fy];
        let share = |x: i32, y: i32| sum(&p, &given, sums[0], at, 0.7, |a, b| (a, b) == (x, y)) / 3.0;
        let mut all = 0.0;
        for x in 16..26 {
            for y in 36..46 {
                let is = share(x, y);
                let far = [x as f32 + 0.5 - at[0], y as f32 + 0.5 - at[1]].map(f32::abs);
                assert!(is > -1e-6 && (is < 1e-6 || far.iter().all(|d| *d <= 2.5)), "{x} {y}: {is}");
                all += is;
            }
        }
        assert!((all - 1.0).abs() < 1e-4, "{all}");
    }
    let of = |dx: i32, dy: i32| sum(&p, &given, sums[0], [20.5, 40.5], 0.0, |a, b| (a, b) == (20 + dx, 40 + dy));
    assert!((of(1, 0) - of(-1, 0)).abs() < 1e-4 && (of(2, 1) - of(1, -2)).abs() < 1e-4 && of(0, 0) > of(1, 0) && of(1, 0) > of(2, 0));
    // And nine, for each of the two places.
    let mut looks = 0;
    let numbers = [1.0 / 64.0, 1.0 / 64.0, 0.3, 0.6, 0.5, 0.01, 0.4];
    value(&p, sums[1], &given.iter().copied().zip(numbers).collect(), &mut |_, _, depth| {
        // Three quarters of the slope's bias; the noise is gone from it.
        assert!((depth - (0.5 - 0.01 * 0.75)).abs() < 1e-6, "{depth}");
        looks += 1;
        0.0
    });
    assert_eq!(looks, 9);
}

#[test]
fn a_mask_of_another_form_is_left_alone() {
    for other in [Other::Used, Other::Apart, Other::Quiet, Other::One] {
        let (before, ..) = mask(other);
        let mut after = before.clone();
        assert!(!even(&mut after), "{}", other as u8);
        assert_eq!(before, after);
    }
}
