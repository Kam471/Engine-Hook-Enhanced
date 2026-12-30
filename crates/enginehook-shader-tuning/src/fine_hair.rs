//! Finer hair where DLSS makes the picture: strands one drawn pixel wide, and no
//! blur over the hair that is near.
//!
//! The title draws hair as ribbons, none narrower than two pixels of the drawn
//! picture: with DLSS at quality that is three of a 4K screen, and most strands
//! are thinner. Such a one is drawn that wide and thinned out by noise, which
//! leaves dots; behind the upscaler a pass of five by five pixels blurs all hair
//! to hide them. That is made for the title's own upscaler. DLSS makes clean
//! lines of strands one pixel wide, and the blur then only smears them.
//!
//! - [`narrow`]: a ribbon is half as wide at the least, with as much more of it
//!   there. One that covers more than that stays as wide as it covers, so hair is
//!   as dense as it was.
//! - [`spare_near`]: the blur leaves hair alone that is drawn large, and goes over
//!   to half a drawn pixel for what is small. Far hair is cards with a picture of
//!   hair, thinned out by noise in even slanted lines; without any blur these stay
//!   in the picture of people who move.
//!
//! The two go together: thin strands under the blur are the same smear, and thick
//! ones without it show their dots.
//!
//! From LarpSandwich Native (MochaMishu, GPL-3.0-or-later), as Cobalt 1.0.0 has
//! them (`tools/pack/src/changes/{strands,hair}.rs`).
//!
//! These change the picture on purpose, so they are off until the settings ask for
//! them (`fine_hair`, with DLSS).

use enginehook_decompiler::clean::{Body, Class, Clean, Compare, Op, Scalar, Stmt, Ty, Value};
use enginehook_decompiler::edit::each_line;

/// The narrowest ribbon, as a part of the title's two pixels.
const PART: f32 = 0.5;
/// How large hair is drawn, in pixels of the drawn picture to a metre: down to
/// the first the blur does nothing (at 2560x1440 a head four to five metres off);
/// at the second it is as wide as it gets.
const FROM: f32 = 420.0;
const WHOLE: f32 = 240.0;
/// How wide that is, in drawn pixels.
const WIDTH: f32 = 0.5;

fn mul(p: &Clean, v: Value) -> Option<[Value; 2]> {
    let d = p.def(v);
    matches!(d.op, Op::FloatMul | Op::FloatMulZero).then(|| [d.args[0], d.args[1]])
}

/// The operand of `v`, if `op` makes it.
fn one(p: &Clean, v: Value, op: Op) -> Option<Value> {
    let d = p.def(v);
    (d.op == op).then_some(d.args[0])
}

/// The other operand of `v = op(k, other)` for a constant near `k`.
fn beside(p: &Clean, v: Value, op: Op, k: f32) -> Option<Value> {
    let d = p.def(v);
    let is = |v: Value| p.constant(v).is_some_and(|bits| (f32::from_bits(bits) - k).abs() <= k.abs() * 1e-4);
    let [a, b] = [d.args[0], d.args[1]];
    (d.op == op).then_some(())?;
    if is(a) { Some(b) } else { is(b).then_some(a) }
}

/// Either order of two operands that `f` takes.
fn either<T>([a, b]: [Value; 2], f: impl Fn(Value, Value) -> Option<T>) -> Option<T> {
    f(a, b).or_else(|| f(b, a))
}

/// Every line that makes a value, with its body and place there.
fn lets(p: &Clean) -> Vec<(Body, usize, Value)> {
    let mut all = Vec::new();
    for (b, lines) in p.bodies.iter().enumerate() {
        all.extend(lines.iter().enumerate().filter_map(|(n, s)| match *s {
            Stmt::Let(v) | Stmt::Do(v) => Some((Body(b as u32), n, v)),
            _ => None,
        }));
    }
    all
}

fn only<T>(mut found: impl Iterator<Item = T>) -> Option<T> {
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

/// What the strands' program has: its width, the strand's own and the least, and
/// how much of a strand is there.
struct Strand {
    body: Body,
    line: usize,
    wide: Value,
    own: Value,
    least: Value,
    /// `there = saturate(more * saturate(own / least))`.
    there: Value,
    more: Value,
    /// The three lines that make the ribbon of the width.
    ribbon: [Value; 3],
}

fn strand(p: &Clean) -> Option<Strand> {
    let all = lets(p);
    let least = |v: Value| {
        let most = beside(p, v, Op::FloatMin, 0.01)?;
        beside(p, most, Op::FloatMax, 1e-6).map(|_| v)
    };
    let (body, line, wide, (own, least)) = only(all.iter().filter_map(|&(b, n, v)| {
        let d = p.def(v);
        (d.op == Op::FloatMax).then_some(())?;
        let found = either([d.args[0], d.args[1]], |own, other| least(other).map(|least| (own, least)))?;
        Some((b, n, v, found))
    }))?;
    let share = |v: Value| {
        let of = mul(p, one(p, v, Op::Saturate)?)?;
        either(of, |a, b| (a == own && one(p, b, Op::Reciprocal) == Some(least)).then_some(()))
    };
    let (there, more) = only(all.iter().filter_map(|&(b, _, v)| {
        (b == body).then_some(())?;
        let of = mul(p, one(p, v, Op::Saturate)?)?;
        either(of, |more, s| share(s).map(|()| (v, more)))
    }))?;
    let readers: Vec<Value> = all.iter().filter(|(_, _, v)| p.def(*v).args.contains(&wide)).map(|l| l.2).collect();
    let ribbon: [Value; 3] = readers.try_into().ok()?;
    let handed = all.iter().filter(|(_, _, v)| p.def(*v).args.contains(&there)).collect::<Vec<_>>();
    let out = matches!(handed[..], [&(b, _, v)] if b == body && matches!(p.def(v).op, Op::Output(_)));
    (out && ribbon.iter().all(|&v| mul(p, v).is_some())).then_some(Strand { body, line, wide, own, least, there, more, ribbon })
}

/// Brings the lines of `body` that `v` hangs on in front of line `to`; `false`
/// when one of them may not go there.
fn bring(p: &mut Clean, body: Body, to: usize, v: Value) -> bool {
    let lines = p.body(body).to_vec();
    let place = |v: Value| lines[to..].iter().position(|s| *s == Stmt::Let(v)).map(|n| n + to);
    let (mut asked, mut moved) = (vec![v], Vec::new());
    while let Some(v) = asked.pop() {
        let Some(n) = place(v).filter(|n| !moved.contains(n)) else { continue };
        let reads = |a| p.access(a).on.is_some_and(|on| p.resources[on.resource.0 as usize].class == Class::Read) && !p.access(a).acts();
        // What a program reads as a list it does not write.
        if !(p.def(v).op.pure() || matches!(p.def(v).op, Op::Access(a) if reads(a) && p.def(v).uniform)) {
            return false;
        }
        moved.push(n);
        p.each_arg(v, |a| asked.push(a));
    }
    moved.sort_unstable();
    let kept = lines.iter().enumerate().filter(|(n, _)| !moved.contains(n));
    let (before, after): (Vec<_>, Vec<_>) = kept.partition(|(n, _)| *n < to);
    let all = before.into_iter().map(|(_, s)| *s).chain(moved.iter().map(|&n| lines[n])).chain(after.into_iter().map(|(_, s)| *s));
    p.bodies[body.0 as usize] = all.collect();
    true
}

/// Strands no wider than one drawn pixel.
pub(crate) fn narrow(p: &mut Clean) -> bool {
    let Some(s) = strand(p) else { return false };
    if !bring(p, s.body, s.line, s.more) {
        return false;
    }
    let (mut width, mut share) = (Value::NONE, Value::NONE);
    // In front of the first line of the ribbon: the width and all it hangs on is
    // there.
    let mut first = true;
    each_line(p, |e, line| {
        let Stmt::Let(v) = *line else { return false };
        if !s.ribbon.contains(&v) {
            return false;
        }
        if std::mem::take(&mut first) {
            let f = Ty::one(Scalar::F32);
            let part = e.constant(Scalar::F32, PART.to_bits());
            let full = e.make(Op::Reciprocal, f, &[s.least], v);
            let own = e.make(Op::FloatMulZero, f, &[s.own, full], v);
            let own = e.make(Op::Saturate, f, &[own], v);
            let there = e.make(Op::FloatMulZero, f, &[s.more, own], v);
            let there = e.make(Op::Saturate, f, &[there], v);
            let covers = e.make(Op::FloatMulZero, f, &[s.wide, there], v);
            let least = e.make(Op::FloatMulZero, f, &[s.least, part], v);
            width = e.make(Op::FloatMax, f, &[least, covers], v);
            let full = e.make(Op::Reciprocal, f, &[width], v);
            share = e.make(Op::FloatMulZero, f, &[covers, full], v);
        }
        e.p.values[v.0 as usize].args.iter_mut().filter(|a| **a == s.wide).for_each(|a| *a = width);
        true
    });
    for (_, _, v) in lets(p) {
        p.values[v.0 as usize].args.iter_mut().filter(|a| **a == s.there).for_each(|a| *a = share);
    }
    !first
}

/// What the blur's program has.
struct Blur {
    /// The line `max(1e-6, spread * spread)`, and that square.
    line: Value,
    square: Value,
    /// Metres the camera sees at the hair from its middle up; and the drawn
    /// picture's height.
    far: Value,
    tall: Value,
    /// The question whether enough of the blur is left, and its body.
    body: Body,
    when: Value,
}

fn blur(p: &Clean) -> Option<Blur> {
    let all = lets(p);
    let (line, square, far, tall) = only(all.iter().filter_map(|&(_, _, line)| {
        let square = beside(p, line, Op::FloatMax, 1e-6)?;
        let [a, b] = mul(p, square)?;
        (a == b && matches!(p.def(a).op, Op::Fused | Op::FusedZero | Op::MulAdd | Op::MulAddZero)).then_some(())?;
        let way = either([p.def(a).args[0], p.def(a).args[1]], |v, _| one(p, v, Op::Saturate))?;
        let (far, tall) = either(mul(p, way)?, |k, over| {
            let far = beside(p, one(p, over, Op::Reciprocal)?, Op::FloatMax, 1e-6)?;
            either(mul(p, far)?, |a, _| one(p, a, Op::FloatAbs))?;
            let tall = beside(p, k, Op::FloatMul, 0.0002).or_else(|| beside(p, k, Op::FloatMulZero, 0.0002))?;
            Some((far, tall))
        })?;
        Some((line, square, far, tall))
    }))?;
    let (body, when) = only(p.bodies.iter().enumerate().flat_map(|(b, lines)| {
        lines.iter().filter_map(move |s| match *s {
            Stmt::If { when, .. } => {
                let much = beside(p, when, Op::Compare(Compare::FloatLe), 1e-6)?;
                one(p, much, Op::Exp2).map(|_| (Body(b as u32), when))
            }
            _ => None,
        })
    }))?;
    p.body(body).contains(&Stmt::Let(line)).then_some(Blur { line, square, far, tall, body, when })
}

/// No blur over hair that is near, half a drawn pixel over hair that is far.
pub(crate) fn spare_near(p: &mut Clean) -> bool {
    let Some(b) = blur(p) else { return false };
    let mut way = Value::NONE;
    let (mut spread, mut asked) = (false, false);
    each_line(p, |e, line| {
        let f = Ty::one(Scalar::F32);
        match line {
            Stmt::Let(v) if *v == b.line => {
                let v = *v;
                let mut k = |x: f32| e.constant(Scalar::F32, x.to_bits());
                let [half, least, slope, start, minus, three, width] =
                    [0.5, 0.001, -1.0 / (FROM - WHOLE), FROM / (FROM - WHOLE), -2.0, 3.0, WIDTH].map(&mut k);
                let half = e.make(Op::FloatMulZero, f, &[b.tall, half], v);
                let far = e.make(Op::FloatMax, f, &[least, b.far], v);
                let far = e.make(Op::Reciprocal, f, &[far], v);
                let large = e.make(Op::FloatMulZero, f, &[half, far], v);
                let gone = e.make(Op::Fused, f, &[large, slope, start], v);
                way = e.make(Op::Saturate, f, &[gone], v);
                let ends = e.make(Op::Fused, f, &[way, minus, three], v);
                let twice = e.make(Op::FloatMulZero, f, &[way, way], v);
                let eased = e.make(Op::FloatMulZero, f, &[twice, ends], v);
                let wide = e.make(Op::FloatMulZero, f, &[eased, width], v);
                let square = e.make(Op::FloatMulZero, f, &[wide, wide], v);
                e.p.values[v.0 as usize].args.iter_mut().filter(|a| **a == b.square).for_each(|a| *a = square);
                spread = true;
                true
            }
            Stmt::If { when, .. } if e.body == b.body.0 as usize && *when == b.when && spread => {
                let none = e.constant(Scalar::F32, 0);
                let far = e.make(Op::Compare(Compare::FloatLt), Ty::one(Scalar::Bool), &[none, way], b.when);
                *when = e.make(Op::BoolAnd, Ty::one(Scalar::Bool), &[*when, far], b.when);
                asked = true;
                true
            }
            _ => false,
        }
    });
    spread && asked
}
