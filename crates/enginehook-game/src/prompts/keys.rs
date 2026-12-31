//! The pictures of keyboard keys and the mouse ([`art`]): drawn by Kole;
//! AeroWeak drew the ones Kole's set has none of. From Tequila v1.0.0
//! (`larp-game/src/prompts/keys.rs`, GPL-3.0-or-later).
//!
//! There a picture is one drawing with its lettering cut out of the white face.
//! Here a key is a cap and a lettering laid on it while the game runs
//! ([`super::live`]), so the lettering's outlines are turned round and filled
//! black. A label the set has none of is drawn from the Windows font as before.

use enginehook_formats::gfx::{Contour, Edge, Point};

use super::{BLACK, WHITE};

mod art;

/// The part of a mouse picture that is to be used.
const ORANGE: [u8; 4] = [0xF9, 0x73, 0x16, 0xFF];

/// One colour of a picture and what it fills.
pub(super) type Layer = ([u8; 4], Vec<Contour>);

/// The outlines of a path in [`art`]'s notation: `M`, `L` and `Q` as in SVG, each
/// outline closed by a `Z`; `None` when it is not one.
pub(super) fn outlines(path: &str) -> Option<Vec<Contour>> {
    path.split_terminator('Z').map(outline).collect()
}

fn outline(path: &str) -> Option<Contour> {
    let mut contour: Option<Contour> = None;
    let starts: Vec<usize> = path.match_indices(|c: char| c.is_ascii_uppercase()).map(|(at, _)| at).collect();
    for (&start, end) in starts.iter().zip(starts.iter().skip(1).copied().chain([path.len()])) {
        let numbers: Vec<i32> = path[start + 1..end].split_ascii_whitespace().map(|n| n.parse().ok()).collect::<Option<_>>()?;
        let edge = match (&path[start..=start], numbers.as_slice()) {
            ("M", &[x, y]) if contour.is_none() => {
                contour = Some(Contour { start: Point { x, y }, edges: Vec::new() });
                continue;
            }
            ("L", &[x, y]) => Edge::Line(Point { x, y }),
            ("Q", &[cx, cy, x, y]) => Edge::Curve { control: Point { x: cx, y: cy }, to: Point { x, y } },
            _ => return None,
        };
        contour.as_mut()?.edges.push(edge);
    }
    contour
}

/// The same outline the other way round: a hole becomes what is filled.
fn turned(contour: &Contour) -> Contour {
    let end = |edge: &Edge<Point>| match *edge {
        Edge::Line(to) | Edge::Curve { to, .. } => to,
    };
    let mut from: Vec<Point> = vec![contour.start];
    from.extend(contour.edges.iter().map(end));
    let edges = contour
        .edges
        .iter()
        .zip(&from)
        .rev()
        .map(|(edge, &to)| match *edge {
            Edge::Line(_) => Edge::Line(to),
            Edge::Curve { control, .. } => Edge::Curve { control, to },
        })
        .collect();
    Contour { start: from[from.len() - 1], edges }
}

/// The empty key: its black edge and its white face.
pub(super) fn cap() -> Option<Vec<Layer>> {
    let (edge, face) = art::CAPS[0];
    Some(vec![(BLACK, outlines(edge)?), (WHITE, outlines(face)?)])
}

/// What `label` is written with on a key.
pub(super) fn lettering(label: &str) -> Option<Vec<Contour>> {
    let (.., path) = art::KEYS.iter().find(|(of, ..)| *of == label)?;
    Some(outlines(path)?.iter().map(turned).collect())
}

/// The mouse picture of `label`, back to front: it needs no key under it.
pub(super) fn drawing(label: &str) -> Option<Vec<Layer>> {
    let of = match label {
        "MW\u{2191}" => "Wheel\u{2191}",
        "MW\u{2193}" => "Wheel\u{2193}",
        other => other,
    };
    let (_, drawn) = art::DRAWINGS.iter().find(|(name, _)| *name == of)?;
    let mut layers = vec![(BLACK, outlines(drawn.edge)?), (WHITE, outlines(drawn.face)?)];
    if !drawn.orange.is_empty() {
        layers.push((ORANGE, outlines(drawn.orange)?));
    }
    Some(layers)
}

#[cfg(test)]
mod tests {
    use enginehook_formats::gfx;

    use super::super::all_labels;
    use super::*;

    /// How often `contours` go round a point.
    fn turns(contours: &[Contour], [x, y]: [f64; 2]) -> i32 {
        let mut turns = 0;
        for contour in contours {
            let mut points = vec![[f64::from(contour.start.x), f64::from(contour.start.y)]];
            for edge in &contour.edges {
                let [ax, ay] = points[points.len() - 1];
                match *edge {
                    Edge::Line(to) => points.push([f64::from(to.x), f64::from(to.y)]),
                    Edge::Curve { control, to } => {
                        let (c, to) = ([f64::from(control.x), f64::from(control.y)], [f64::from(to.x), f64::from(to.y)]);
                        for n in 1..=8 {
                            let t = f64::from(n) / 8.0;
                            let at = |a: f64, c: f64, b: f64| (1.0 - t) * (1.0 - t) * a + 2.0 * t * (1.0 - t) * c + t * t * b;
                            points.push([at(ax, c[0], to[0]), at(ay, c[1], to[1])]);
                        }
                    }
                }
            }
            for pair in points.windows(2) {
                let [[ax, ay], [bx, by]] = [pair[0], pair[1]];
                let left = (bx - ax) * (y - ay) - (x - ax) * (by - ay);
                turns += match (ay <= y, by <= y) {
                    (true, false) if left > 0.0 => 1,
                    (false, true) if left < 0.0 => -1,
                    _ => 0,
                };
            }
        }
        turns
    }

    #[test]
    fn every_label_has_a_picture_of_the_set() {
        for label in all_labels() {
            assert!(lettering(label).is_some() != drawing(label).is_some(), "{label}: one of the two");
        }
        assert!(lettering("?").is_none() && drawing("?").is_none());
        for key in ["Ctrl", "Alt", "Tab", "Caps", "Shift", "Esc", "Space"] {
            assert!(lettering(key).is_some(), "{key}");
        }
    }

    #[test]
    fn a_lettering_fills_what_its_outlines_enclose_as_the_cap_does() {
        let mut pictures: Vec<(&str, Vec<Contour>)> = cap().unwrap().into_iter().map(|(_, c)| ("cap", c)).collect();
        for label in all_labels() {
            pictures.extend(lettering(label).map(|c| (label, c)));
            pictures.extend(drawing(label).into_iter().flatten().map(|(_, c)| (label, c)));
        }
        for (label, contours) in pictures {
            assert!(gfx::shape(0, BLACK, &contours).is_some(), "{label}");
            assert!(contours.iter().flat_map(Contour::points).all(|p| (0..=1280).contains(&p.x) && (0..=1280).contains(&p.y)), "{label}");
            let grid = (7..1280).step_by(13).flat_map(|x| (7..1280).step_by(13).map(move |y| [f64::from(x), f64::from(y)]));
            let mut filled = 0;
            for at in grid {
                let turns = turns(&contours, at);
                assert!((0..=1).contains(&turns), "{label} at {at:?}: {turns}");
                filled += turns;
            }
            assert!(filled > 0, "{label}");
        }
        // The letter's stem, and beside it.
        let i = lettering("I").unwrap();
        assert_eq!((turns(&i, [640.0, 640.0]), turns(&i, [300.0, 640.0])), (1, 0));
        // The hole of an O stays one.
        assert_eq!(turns(&lettering("O").unwrap(), [640.0, 640.0]), 0);
    }

    #[test]
    fn turned_twice_an_outline_is_itself() {
        let contours = outlines(art::CAPS[0].0).unwrap();
        assert_eq!(turned(&turned(&contours[0])), contours[0]);
        assert_eq!((turns(&contours, [640.0; 2]), turns(&[turned(&contours[0])], [640.0; 2])), (1, -1));
    }
}
