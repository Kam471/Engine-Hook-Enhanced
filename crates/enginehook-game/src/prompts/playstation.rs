//! PlayStation prompts in place of the title's Xbox button pictures, drawn
//! into the shapes each icon already has (the hook can redraw an icon's
//! shapes, not add any).
//!
//! The pictures were drawn by Kole, the triangle by AeroWeak; [`art`] holds their
//! outlines. A shape is one colour, so an icon is drawn in layers: a black
//! silhouette at the back, then its white face with the symbol or lettering
//! cut out of it, so that the black shows through. The direction pad's arrows
//! not pressed are a grey layer of their own. The icon's shapes left over are
//! drawn empty. From Tequila v1.0.0 (`larp-game/src/prompts/playstation.rs`,
//! GPL-3.0-or-later). An icon the title animates, or one with fewer shapes than the
//! picture has layers, keeps the title's picture.

use enginehook_formats::gfx::{self, Contour, Edge, Point, ShapeBody};
use enginehook_keys::controls::PadControl;

use super::keys::{Layer, outlines};
use super::{BLACK, CELL_TWIPS, Icons, Refusal, WHITE, controls, read_icons};

mod art;

/// The direction pad's arrows that are not pressed.
pub(super) const GREY: [u8; 4] = [0x68, 0x68, 0x68, 0xFF];

/// A layer of `paths` in one colour.
pub(super) fn layer(rgba: [u8; 4], paths: &[&str]) -> Option<Layer> {
    let outlines = paths.iter().map(|path| outlines(path)).collect::<Option<Vec<_>>>()?;
    Some((rgba, outlines.concat()))
}

/// The disc of a button or a stick, `cut` out of its face.
fn disc(cut: &[&str]) -> Option<Vec<Layer>> {
    let face = [&[art::DISC], cut].concat();
    Some(vec![layer(BLACK, &[art::DISC_EDGE])?, layer(WHITE, &face)?])
}

/// A cap in a silhouette of its own, `label` cut out of its face.
fn cap(edge: &str, face: &str, label: &str) -> Option<Vec<Layer>> {
    Some(vec![layer(BLACK, &[edge])?, layer(WHITE, &[face, label])?])
}

/// The upper arrow at `path` turned to `direction` about the cell's middle.
fn arrow(path: &str, direction: PadControl) -> Option<Vec<Contour>> {
    let turn = |Point { x, y }: Point| match direction {
        PadControl::Right => Point { x: CELL_TWIPS - y, y: x },
        PadControl::Down => Point { x: CELL_TWIPS - x, y: CELL_TWIPS - y },
        PadControl::Left => Point { x: y, y: CELL_TWIPS - x },
        _ => Point { x, y },
    };
    Some(outlines(path)?.iter().map(|outline| outline.map(turn)).collect())
}

/// The direction pad, its `pressed` arrows white and the others grey.
fn direction_pad(pressed: &[PadControl]) -> Option<Vec<Layer>> {
    use PadControl as C;
    let arrows = |path, wanted: &dyn Fn(&C) -> bool| {
        [C::Up, C::Right, C::Down, C::Left]
            .into_iter()
            .filter(|direction| wanted(direction))
            .map(|direction| arrow(path, direction))
            .collect::<Option<Vec<_>>>()
            .map(|arrows| arrows.concat())
    };
    let mut layers = vec![
        (BLACK, arrows(art::ARROW_EDGE, &|_| true)?),
        (GREY, arrows(art::ARROW, &|direction| !pressed.contains(direction))?),
        (WHITE, arrows(art::ARROW, &|direction| pressed.contains(direction))?),
    ];
    layers.retain(|(_, outlines)| !outlines.is_empty());
    Some(layers)
}

/// The picture of an icon by its number (`super::ICONS`), back to front.
fn picture(number: u32) -> Option<Vec<Layer>> {
    use art::{
        CIRCLE, CROSS, L3, LEFT, R3, RIGHT, SQUARE, TILT_DOWN, TILT_LEFT, TILT_RIGHT, TILT_UP,
        TRIANGLE, TURN_BACK, TURN_CLOCKWISE,
    };
    match number {
        4..=7 | 10 | 11 => direction_pad(controls(number)?),
        // The whole pad, once with no arrow pressed and once with them all.
        8 => direction_pad(&[]),
        9 => direction_pad(controls(number)?),
        12 => disc(&[LEFT, TILT_UP]),
        13 => disc(&[LEFT, TILT_DOWN]),
        14 => disc(&[LEFT, TILT_LEFT]),
        15 => disc(&[LEFT, TILT_RIGHT]),
        16 => disc(&[L3]),
        17 => disc(&[LEFT]),
        18 => disc(&[LEFT, TILT_UP, TILT_DOWN]),
        19 => disc(&[LEFT, TILT_LEFT, TILT_RIGHT]),
        20 => disc(&[LEFT, TURN_CLOCKWISE]),
        21 => disc(&[RIGHT, TILT_UP]),
        22 => disc(&[RIGHT, TILT_DOWN]),
        23 => disc(&[RIGHT, TILT_LEFT]),
        24 => disc(&[RIGHT, TILT_RIGHT]),
        25 => disc(&[R3]),
        26 => disc(&[RIGHT]),
        27 => disc(&[RIGHT, TILT_UP, TILT_DOWN]),
        28 => disc(&[RIGHT, TILT_LEFT, TILT_RIGHT]),
        29 => disc(&[RIGHT, TURN_CLOCKWISE]),
        30 => disc(&[CROSS]),
        31 => disc(&[CIRCLE]),
        32 => disc(&[SQUARE]),
        33 => disc(&[TRIANGLE]),
        34 => cap(art::BUMPER_EDGE, art::BUMPER, art::L1),
        35 => cap(art::TRIGGER_EDGE, art::TRIGGER, art::L2),
        36 => cap(art::BUMPER_EDGE, art::BUMPER, art::R1),
        37 => cap(art::TRIGGER_EDGE, art::TRIGGER, art::R2),
        38 => Some(vec![
            layer(BLACK, &[art::OPTIONS_PILL_EDGE])?,
            layer(BLACK, &[art::OPTIONS_LINES_EDGE])?,
            layer(WHITE, &[art::OPTIONS])?,
        ]),
        39 => cap(art::TOUCHPAD_EDGE, art::TOUCHPAD, ""),
        58 => disc(&[LEFT, TURN_BACK]),
        59 => disc(&[RIGHT, TURN_BACK]),
        _ => None,
    }
}

/// The new bodies of an icon's shapes, back to front, those past the
/// picture's layers empty; `None` when the icon has too few for it.
fn redrawn(number: u32, shapes: &[u16]) -> Option<Vec<ShapeBody>> {
    drawn_as(&picture(number)?, shapes)
}

/// `layers` as the bodies of an icon's `shapes`, both back to front; the shapes
/// past the layers are empty. `None` when there are too few.
pub(super) fn drawn_as(layers: &[Layer], shapes: &[u16]) -> Option<Vec<ShapeBody>> {
    let empty = (BLACK, Vec::new());
    (layers.len() <= shapes.len()).then_some(())?;
    shapes
        .iter()
        .zip(layers.iter().chain(std::iter::repeat(&empty)))
        .map(|(&shape, (rgba, outlines))| gfx::shape(shape, *rgba, outlines))
        .collect()
}

/// `movie` with PlayStation pictures in the known icons.
#[cfg_attr(
    not(any(windows, test)),
    expect(dead_code, reason = "only the Windows hook draws the symbols")
)]
pub(crate) fn playstation(movie: &[u8]) -> Result<Vec<u8>, Refusal> {
    let Icons { movie, icons } = read_icons(movie)?;
    let bodies: Vec<ShapeBody> = icons
        .iter()
        .filter_map(|(number, shapes)| {
            let bodies = redrawn(*number, shapes);
            // An icon that keeps the title's picture is found from here. `tracing` is a
            // Windows-only dependency of this crate, so the log is too.
            #[cfg(windows)]
            tracing::info!(
                icon = number,
                shapes = shapes.len(),
                drawn = bodies.is_some(),
                "prompts: PlayStation icon"
            );
            bodies
        })
        .flatten()
        .collect();
    if bodies.is_empty() {
        return Err(Refusal::NothingDrawn);
    }
    movie.replace_shapes(&bodies).ok_or(Refusal::Unreadable)
}

type Twips = [f64; 2];

/// The middle of the cell, for the mouse drawn over a key ([`super::mouse`]).
pub(super) const CELL_MIDDLE: Twips = [CELL_TWIPS as f64 / 2.0; 2];

fn reversed(contour: &Contour<Twips>) -> Contour<Twips> {
    let mut points = vec![contour.start];
    points.extend(contour.edges.iter().map(|edge| match *edge {
        Edge::Line(to) | Edge::Curve { to, .. } => to,
    }));
    let edges = contour
        .edges
        .iter()
        .enumerate()
        .rev()
        .map(|(index, edge)| match *edge {
            Edge::Line(_) => Edge::Line(points[index]),
            Edge::Curve { control, .. } => Edge::Curve {
                control,
                to: points[index],
            },
        })
        .collect();
    Contour {
        start: *points.last().unwrap_or(&contour.start),
        edges,
    }
}

pub(super) fn ring(outline: Contour<Twips>, shrunk: &Contour<Twips>) -> Vec<Contour<Twips>> {
    vec![outline, reversed(shrunk)]
}

pub(super) fn rounded_box(middle: Twips, half: [f64; 2], radius: f64) -> Contour<Twips> {
    let [x, y] = middle;
    let (left, right, top, bottom) = (x - half[0], x + half[0], y - half[1], y + half[1]);
    let corner = |control: Twips, to: Twips| Edge::Curve { control, to };
    let start = [left + radius, top];
    Contour {
        start,
        edges: vec![
            Edge::Line([right - radius, top]),
            corner([right, top], [right, top + radius]),
            Edge::Line([right, bottom - radius]),
            corner([right, bottom], [right - radius, bottom]),
            Edge::Line([left + radius, bottom]),
            corner([left, bottom], [left, bottom - radius]),
            Edge::Line([left, top + radius]),
            corner([left, top], start),
        ],
    }
}

#[expect(clippy::cast_possible_truncation, reason = "a position near one icon")]
pub(super) fn rounded(contours: &[Contour<Twips>]) -> Vec<Contour> {
    contours
        .iter()
        .map(|contour| {
            contour.map(|[x, y]| Point {
                x: x.round() as i32,
                y: y.round() as i32,
            })
        })
        .collect()
}

#[cfg(test)]
pub(super) mod tests;
