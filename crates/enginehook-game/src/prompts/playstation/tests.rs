use enginehook_keys::controls::PadControl;
use enginehook_formats::gfx::{self, Contour, Edge, Movie, Point, ShapeLook};

use super::super::fixtures::{icon_movie, known_icons};
use super::super::keys::outlines;
use super::super::{BLACK, Glyph, ICONS, Refusal, WHITE, controls};
use super::{GREY, picture, playstation, redrawn};

const LETTERS: [u8; 4] = [10, 20, 30, 0xFF];

/// A shape of one rectangle in one colour.
fn solid(id: u16, rgba: [u8; 4], [left, top, right, bottom]: [i32; 4]) -> gfx::ShapeBody {
    let point = |x, y| Point { x, y };
    let rectangle = Contour {
        start: point(left, top),
        edges: [
            point(right, top),
            point(right, bottom),
            point(left, bottom),
            point(left, top),
        ]
        .map(Edge::Line)
        .to_vec(),
    };
    gfx::shape(id, rgba, &[rectangle]).unwrap()
}

/// The icon number that pictures `wanted` alone.
fn number_of(wanted: PadControl) -> u32 {
    known_icons()
        .into_iter()
        .find(|&(number, _)| controls(number) == Some(&[wanted][..]))
        .unwrap()
        .0
}

fn is_trigger(number: u32) -> bool {
    matches!(
        controls(number),
        Some([PadControl::LeftTrigger | PadControl::RightTrigger])
    )
}

/// The fixture icons drawn like the title's: a frame filling the
/// 1280-twip cell, a shape, then the letter. A trigger's last two shapes
/// are its two letters, the left one first.
pub(in super::super) fn title_like() -> Vec<u8> {
    let fixture = icon_movie(&known_icons());
    let movie = Movie::parse(&fixture).unwrap();
    let bodies: Vec<_> = known_icons()
        .into_iter()
        .flat_map(|(number, shapes)| {
            let (next, front) = if is_trigger(number) {
                ([300, 320, 600, 960], [680, 320, 980, 960])
            } else {
                ([200, 200, 1080, 1080], [440, 320, 840, 960])
            };
            [
                solid(shapes[0], WHITE, [0, 0, 1280, 1280]),
                solid(shapes[1], LETTERS, next),
                solid(shapes[2], LETTERS, front),
            ]
        })
        .collect();
    movie.replace_shapes(&bodies).unwrap()
}

pub(in super::super) fn square(_: char) -> Option<Glyph> {
    Some(Glyph {
        contours: vec![Contour {
            start: [0.0, 0.0],
            edges: [[0.0, 0.5], [0.5, 0.5], [0.5, 0.0], [0.0, 0.0]]
                .map(Edge::Line)
                .to_vec(),
        }],
        advance_ems: 0.6,
    })
}

fn look(movie: &[u8], id: u16) -> Option<ShapeLook> {
    Movie::parse(movie).unwrap().shape_look(id)
}

/// The points an outline runs through, its curves in eight steps.
fn through(outline: &Contour) -> Vec<[f64; 2]> {
    let place = |p: Point| [f64::from(p.x), f64::from(p.y)];
    let mut points = vec![place(outline.start)];
    for edge in &outline.edges {
        let from = *points.last().unwrap();
        let [control, to] = edge.points().map(place);
        points.extend((1..=8).map(|step| {
            let t = f64::from(step) / 8.0;
            [0, 1].map(|axis| {
                let near = from[axis] + (control[axis] - from[axis]) * t;
                let far = control[axis] + (to[axis] - control[axis]) * t;
                near + (far - near) * t
            })
        }));
    }
    points
}

/// How many times a layer's outlines go clockwise round a point: 1 is
/// filled and 0 is not; any other is outlines on top of each other.
pub(in super::super) fn turns(layer: &[Contour], [x, y]: [f64; 2]) -> i32 {
    layer
        .iter()
        .map(|outline| {
            through(outline)
                .windows(2)
                .map(|pair| {
                    let [[ax, ay], [bx, by]] = [pair[0], pair[1]];
                    let left = (bx - ax) * (y - ay) - (x - ax) * (by - ay);
                    match (ay <= y, by <= y) {
                        (true, false) if left > 0.0 => 1,
                        (false, true) if left < 0.0 => -1,
                        _ => 0,
                    }
                })
                .sum::<i32>()
        })
        .sum()
}

/// The colour an icon shows at a point of its cell.
fn colour(number: u32, x: f64, y: f64) -> Option<[u8; 4]> {
    picture(number)
        .unwrap()
        .iter()
        .rev()
        .find(|(_, outlines)| turns(outlines, [x, y]) != 0)
        .map(|(rgba, _)| *rgba)
}

#[test]
fn every_known_icon_has_a_picture() {
    let original = title_like();

    let drawn = playstation(&original).unwrap();

    for &(number, _) in ICONS {
        assert!(picture(number).is_some(), "icon {number}");
    }
    for (number, shapes) in known_icons() {
        let layers = picture(number).unwrap();
        for (index, &shape) in shapes.iter().enumerate() {
            let after = look(&drawn, shape).unwrap();
            assert_ne!(Some(after), look(&original, shape), "icon {number}");
            match layers.get(index) {
                Some((rgba, _)) => assert_eq!(after.rgba, Some(*rgba), "icon {number}"),
                // A shape left over shows nothing of the title's picture.
                None => assert_eq!((after.low, after.high), (Point { x: 0, y: 0 }, Point { x: 0, y: 0 })),
            }
        }
    }
    assert!(picture(3).is_none());
}

#[test]
fn every_layer_is_closed_in_the_cell_and_fills_each_point_once() {
    for &(number, _) in ICONS {
        for (rgba, outlines) in picture(number).unwrap() {
            assert!(gfx::shape(1, rgba, &outlines).is_some(), "icon {number}");
            for point in outlines.iter().flat_map(Contour::points) {
                assert!((0..=1280).contains(&point.x), "icon {number}");
                assert!((0..=1280).contains(&point.y), "icon {number}");
            }
            for x in (7..1280).step_by(33) {
                for y in (7..1280).step_by(33) {
                    let turns = turns(&outlines, [f64::from(x), f64::from(y)]);
                    assert!((0..=1).contains(&turns), "icon {number} at {x} {y}: {turns}");
                }
            }
        }
    }
}

#[test]
fn a_buttons_symbol_is_cut_out_of_its_white_disc() {
    use PadControl as C;
    // The black edge, the white face, and nothing outside the disc.
    for button in [C::A, C::B, C::X, C::Y] {
        let number = number_of(button);
        assert_eq!(colour(number, 640.0, 50.0), Some(BLACK), "{button:?}");
        assert_eq!(colour(number, 640.0, 150.0), Some(WHITE), "{button:?}");
        assert_eq!(colour(number, 60.0, 60.0), None, "{button:?}");
    }
    // The cross is black in the middle, the others are open there.
    let middles = [C::A, C::B, C::X, C::Y].map(|button| colour(number_of(button), 640.0, 640.0));
    assert_eq!(middles, [Some(BLACK), Some(WHITE), Some(WHITE), Some(WHITE)]);
    // The left of the circle and of the square, and the triangle's base.
    assert_eq!(colour(number_of(C::B), 305.0, 640.0), Some(BLACK));
    assert_eq!(colour(number_of(C::X), 360.0, 640.0), Some(BLACK));
    assert_eq!(colour(number_of(C::Y), 640.0, 900.0), Some(BLACK));
    assert_eq!(colour(number_of(C::Y), 640.0, 1000.0), Some(WHITE));
}

#[test]
fn the_direction_pads_pressed_arrows_are_white() {
    let arrows = |number| {
        [(640.0, 200.0), (1080.0, 640.0), (640.0, 1080.0), (200.0, 640.0)]
            .map(|(x, y)| colour(number, x, y).unwrap())
    };
    // Up, right, down, left.
    assert_eq!(arrows(4), [WHITE, GREY, GREY, GREY]);
    assert_eq!(arrows(5), [GREY, GREY, WHITE, GREY]);
    assert_eq!(arrows(6), [GREY, GREY, GREY, WHITE]);
    assert_eq!(arrows(7), [GREY, WHITE, GREY, GREY]);
    assert_eq!(arrows(8), [GREY; 4]);
    assert_eq!(arrows(9), [WHITE; 4]);
    assert_eq!(arrows(10), [WHITE, GREY, WHITE, GREY]);
    assert_eq!(arrows(11), [GREY, WHITE, GREY, WHITE]);
    // The title draws the whole pad in two shapes.
    assert_eq!([8, 9].map(|number| picture(number).unwrap().len()), [2, 2]);
}

#[test]
fn a_sticks_arrowheads_point_the_way_it_tilts() {
    // Where the arrowheads up, right, down and left of the letter are.
    let heads = |number| {
        [(640.0, 250.0), (1030.0, 640.0), (640.0, 1030.0), (250.0, 640.0)]
            .map(|(x, y)| colour(number, x, y) == Some(BLACK))
    };
    for (left, right, expected) in [
        (12, 21, [true, false, false, false]),
        (13, 22, [false, false, true, false]),
        (14, 23, [false, false, false, true]),
        (15, 24, [false, true, false, false]),
        (17, 26, [false; 4]),
        (18, 27, [true, false, true, false]),
        (19, 28, [false, true, false, true]),
    ] {
        assert_eq!(heads(left), expected, "icon {left}");
        assert_eq!(heads(right), expected, "icon {right}");
    }
    // A stick turned clockwise has its arrow's head on the left.
    for (number, head, open) in [(20, 238.0, 400.0), (58, 1042.0, 880.0)] {
        assert_eq!(colour(number, head, 600.0), Some(BLACK), "icon {number}");
        assert_eq!(colour(number, open, 380.0), Some(WHITE), "icon {number}");
    }
}

#[test]
fn an_icon_with_too_few_shapes_keeps_its_picture() {
    // Up alone is three colours, a button two.
    assert!(redrawn(4, &[1, 2]).is_none());
    assert!(redrawn(4, &[1, 2, 3]).is_some());
    assert!(redrawn(30, &[1]).is_none());
    assert_eq!(redrawn(30, &[1, 2, 3, 4, 5]).unwrap().len(), 5);
}

#[test]
fn a_path_that_is_not_one_is_refused() {
    assert!(outlines("M0 0L10 0L0 10L0 0Z").is_some());
    assert_eq!(outlines("").unwrap().len(), 0);
    for path in ["L10 0Z", "M0 0L10Z", "M0 0C1 1 2 2 3 3Z", "M0 0Lx 1Z", "M0 0M1 1Z", "Z"] {
        assert!(outlines(path).is_none(), "{path}");
    }
}

#[test]
fn a_movie_that_is_not_the_icon_movie_is_refused() {
    assert_eq!(playstation(b"GFX"), Err(Refusal::NotIconMovie));
    // 19 known icons, the face buttons among them: some other movie.
    let mut icons = known_icons();
    icons.retain(|&(number, _)| number >= 21);
    icons.truncate(19);
    assert_eq!(playstation(&icon_movie(&icons)), Err(Refusal::NotIconMovie));
}
