//! The edges of the sun's shadows without grain, where DLSS makes the picture.
//!
//! For each drawn pixel the title compares three times with the sun's map, on
//! circles of 2, 1 and half a texel that blue noise turns, another way in each
//! picture; the same noise moves the depth it compares with. Its own smoothing over
//! time makes an edge of some six texels of that. DLSS runs in its place and does
//! not know the noise: shadows of leaves, which are edges all over, boil.
//!
//! Here nine comparisons lie over the same five by five texels, with weights that
//! rise and fall evenly round the place itself and are the same in every picture;
//! the card's own filter makes four texels of each. The part of the bias that went
//! by the noise, 0 to 1 times what the slope asks for, is three quarters always.
//!
//! Reckoned for made-up leaves and a smoothing that takes a tenth of each new
//! picture: what a pixel changes from one to the next is a fifth of what it was
//! where a texel covers two drawn pixels, and two fifths where it covers one.
//! Four comparisons over three by three texels were better near by only, and worse
//! where a pixel covers several texels.
//!
//! Soft shadows stay the title's: they look round with the noise, and this is a
//! factor of theirs, so they boil less and not nought.
//!
//! The idea, its reason and the three quarters are from Cobalt 1.0.0
//! (`tools/pack/src/changes/sunedges.rs`, GPL-3.0-or-later), which has the four.
//! This changes the picture on purpose, so it is off until the settings ask for it.

use enginehook_decompiler::clean::{Access, AccessId, Address, Clean, Op, Scalar, Stmt, Ty, Value, What};
use enginehook_decompiler::edit::{Edit, each_line};

const F: Ty = Ty::one(Scalar::F32);
/// The part of the bias by slope that stands in the noise's place.
const BIAS: f32 = 0.75;

/// Three comparisons round one place, and the line that adds them up.
struct Three {
    sum: Value,
    /// The comparisons and the line that adds the first two.
    gone: [Value; 4],
    look: Access,
    /// For each side: what a texel measures, and the place.
    sides: [[Value; 2]; 2],
    depth: Value,
    /// What the noise is multiplied with in the depth, and the noise.
    slope: Value,
    noise: Value,
}

/// Every line that makes a value.
fn lets(p: &Clean) -> Vec<Value> {
    let of = |s: &Stmt| match *s {
        Stmt::Let(v) | Stmt::Do(v) => Some(v),
        _ => None,
    };
    p.bodies.iter().flatten().filter_map(of).collect()
}

/// The comparison that `v` is: its access, the place and the depth.
fn compared(p: &Clean, v: Value) -> Option<(Access, [Value; 2], Value)> {
    let Op::Access(id) = p.def(v).op else { return None };
    let a = *p.access(id);
    let (Address::Texel([Some(x), Some(y), None, None]), What::Sample { mask: 1, how }) = (a.at, a.what) else { return None };
    (p.ty(v) == F && how.offset == [None; 3] && how.least.is_none()).then_some((a, [x, y], how.against?))
}

/// `texel` and `middle` of three places `texel * way + middle`.
fn across(p: &Clean, places: [Value; 3]) -> Option<[Value; 2]> {
    let defs = places.map(|v| *p.def(v));
    let [first, ..] = defs;
    let middle = first.args[2];
    defs.iter().all(|d| d.op == Op::Fused && d.args[2] == middle).then_some(())?;
    let all = |v: &Value| defs.iter().all(|d| d.args[..2].contains(v));
    let texel = first.args[..2].iter().copied().find(all)?;
    p.def(texel).uniform.then_some([texel, middle])
}

/// The slope and the noise in `depth = -slope * (noise, or something + noise) + rest`.
fn biased(p: &Clean, depth: Value) -> Option<[Value; 2]> {
    let d = p.def(depth);
    let [slope, by, _, _] = d.args;
    (d.op == Op::Fused && p.def(slope).op == Op::FloatNeg).then_some(())?;
    let Op::Join(join) = p.def(by).op else { return None };
    let set: Vec<Value> = p.bodies.iter().flatten().filter_map(|s| match *s {
        Stmt::Set(j, v) if j == join => Some(v),
        _ => None,
    }).collect();
    let noise = set.iter().copied().find(|&v| p.def(v).op == Op::Fraction)?;
    let more = |v: Value| p.def(v).op == Op::FloatAdd && p.def(v).args[..2].contains(&noise);
    (set.len() == 2 && set.iter().all(|&v| v == noise || more(v))).then_some([slope, noise])
}

fn three(p: &Clean, sum: Value) -> Option<Three> {
    let add = |v: Value| {
        let d = p.def(v);
        (d.op == Op::FloatAdd).then(|| [d.args[0], d.args[1]])
    };
    let [a, b] = add(sum)?;
    let (pair, c) = if add(a).is_some() { (a, b) } else { (b, a) };
    let [a, b] = add(pair)?;
    let all = [a, b, c].map(|v| compared(p, v));
    let [Some(a_), Some(b_), Some(c_)] = all else { return None };
    let how = |a: &Access| a.sampling().map(|how| (how.sampler, how.level));
    let same = |o: &(Access, [Value; 2], Value)| o.0.on == a_.0.on && how(&o.0) == how(&a_.0) && o.2 == a_.2;
    (same(&b_) && same(&c_)).then_some(())?;
    let sides = [across(p, [a_.1[0], b_.1[0], c_.1[0]])?, across(p, [a_.1[1], b_.1[1], c_.1[1]])?];
    let [slope, noise] = biased(p, a_.2)?;
    Some(Three { sum, gone: [a, b, c, pair], look: a_.0, sides, depth: a_.2, slope, noise })
}

/// Whether nothing but the sum hangs on what goes.
fn alone(p: &Clean, t: &Three) -> bool {
    let mut others = 0;
    for v in lets(p).into_iter().filter(|v| *v != t.sum && !t.gone.contains(v)) {
        p.each_arg(v, |a| others += usize::from(t.gone.contains(&a)));
    }
    for s in p.bodies.iter().flatten() {
        others += match s {
            Stmt::Set(_, v) | Stmt::If { when: v, .. } => usize::from(t.gone.contains(v)),
            _ => 0,
        };
    }
    others == 0
}

/// The three places along one side, each with its share. The card's filter takes two
/// texels at a time; the shares of the five are the parts of a hill four texels wide,
/// `3/4 (1 - x²)` with x in half widths, that lie over them.
fn side(e: &mut Edit, at: Value, texel: Value, for_: Value) -> [(Value, Value); 3] {
    let k = |e: &mut Edit, x: f32| e.constant(Scalar::F32, x.to_bits());
    let full = e.make(Op::Reciprocal, F, &[texel], for_);
    let place = e.make(Op::FloatMulZero, F, &[at, full], for_);
    let [half, minus] = [0.5, -1.0].map(|x| k(e, x));
    let whole = e.make(Op::Floor, F, &[place], for_);
    let middle = e.make(Op::FloatAdd, F, &[whole, half], for_);
    let t = {
        let back = e.make(Op::FloatNeg, F, &[middle], for_);
        e.make(Op::FloatAdd, F, &[place, back], for_)
    };
    // How much of the hill lies in front of each of the four edges between the five:
    // 1/2 + 3/4 x - 1/4 x³.
    let before = [-1.5f32, -0.5, 0.5, 1.5].map(|edge| {
        let [edge, by, quarter, three] = [edge * 0.5, -0.5, -0.25, 0.75].map(|x| k(e, x));
        let x = e.make(Op::Fused, F, &[t, by, edge], for_);
        let square = e.make(Op::FloatMulZero, F, &[x, x], for_);
        let slope = e.make(Op::Fused, F, &[square, quarter, three], for_);
        e.make(Op::Fused, F, &[x, slope, half], for_)
    });
    let less = |e: &mut Edit, a: Value, b: Value| e.make(Op::Fused, F, &[b, minus, a], for_);
    let one = k(e, 1.0);
    let shares = [before[0], less(e, before[1], before[0]), less(e, before[2], before[1]), less(e, before[3], before[2]), less(e, one, before[3])];
    // Two texels in one look: the place between them that gives each its share.
    let both = |e: &mut Edit, first: f32, second: Value, share: Value| {
        let over = e.make(Op::Reciprocal, F, &[share], for_);
        let way = e.make(Op::FloatMulZero, F, &[second, over], for_);
        let from = k(e, first);
        let from = e.make(Op::FloatAdd, F, &[middle, from], for_);
        let at = e.make(Op::FloatAdd, F, &[from, way], for_);
        (e.make(Op::FloatMulZero, F, &[at, texel], for_), share)
    };
    let one_two = both(e, -2.0, shares[1], before[1]);
    let share = less(e, before[3], before[1]);
    let three_four = both(e, 0.0, shares[3], share);
    let two = k(e, 2.0);
    let last = e.make(Op::FloatAdd, F, &[middle, two], for_);
    let last = e.make(Op::FloatMulZero, F, &[last, texel], for_);
    [one_two, three_four, (last, shares[4])]
}

/// Nine comparisons that stay where they are in place of three that turn.
pub(crate) fn even(p: &mut Clean) -> bool {
    let places: Vec<Three> = lets(p).into_iter().filter_map(|v| three(p, v)).collect();
    // (One where nothing lies before the sun; with leaves and glass, two. Each half of
    // the picture's pixels has its own.)
    if !matches!(places.len(), 2 | 4) || !places.iter().all(|t| alone(p, t)) {
        return false;
    }
    each_line(p, |e, line| {
        let Stmt::Let(v) = *line else { return false };
        if places.iter().any(|t| t.gone.contains(&v)) {
            e.drop_line();
            return true;
        }
        let Some(t) = places.iter().find(|t| t.sum == v) else { return false };
        let k = |e: &mut Edit, x: f32| e.constant(Scalar::F32, x.to_bits());
        let [part, minus] = [BIAS, -1.0].map(|x| k(e, x));
        let more = e.make(Op::Fused, F, &[t.noise, minus, part], v);
        let depth = e.make(Op::Fused, F, &[t.slope, more, t.depth], v);
        // (Four maps lie above each other: a texel is a quarter as high as wide.)
        let quarter = k(e, 0.25);
        let high = e.make(Op::FloatMulZero, F, &[t.sides[1][0], quarter], v);
        let along = side(e, t.sides[0][1], t.sides[0][0], v);
        let down = side(e, t.sides[1][1], high, v);
        let first = *e.p.def(t.gone[0]);
        let mut rows = down.map(|(y, share)| {
            let looks = along.map(|(x, part)| {
                let mut look = t.look;
                look.at = Address::Texel([Some(x), Some(y), None, None]);
                if let What::Sample { how, .. } = &mut look.what {
                    how.against = Some(depth);
                }
                e.p.accesses.push(look);
                let id = AccessId(e.p.accesses.len() as u32 - 1);
                let light = e.effect(enginehook_decompiler::clean::Def { op: Op::Access(id), ..first });
                (light, part)
            });
            let mut row = e.make(Op::FloatMulZero, F, &[looks[0].0, looks[0].1], v);
            for (light, part) in &looks[1..] {
                row = e.make(Op::Fused, F, &[*light, *part, row], v);
            }
            (row, share)
        }).into_iter();
        // Three times the light: the program takes a third of the sum.
        let (row, share) = rows.next().expect("three rows");
        let mut light = e.make(Op::FloatMulZero, F, &[row, share], v);
        for (row, share) in rows {
            light = e.make(Op::Fused, F, &[row, share, light], v);
        }
        let three = k(e, 3.0);
        let def = e.def(Op::FloatMulZero, F, &[light, three], v);
        e.p.values[v.0 as usize] = def;
        true
    })
}
