//! Every text of the menu fits its place, and the menu drawn over a made-up
//! scene at the usual output sizes, written as PNG files to be looked at.

use enginehook_d3d12::overlay::panel::canvas::{Canvas, Ink, Paint};
use enginehook_d3d12::overlay::panel::draw::GROUND;
use enginehook_settings::achievements::pictures::Pictures;
use enginehook_settings::achievements::{Standing, Standings};
use enginehook_settings::effects::Effect;
use enginehook_settings::group::{Page, State};
use enginehook_settings::input::Key;
use enginehook_settings::knobs::{KNOB_COUNT, KNOBS, Knob};
use enginehook_settings::menu::{Action, Menu, Row, Tab};
use enginehook_settings::menu_view::{self, Font, Hit, Look, MenuView, Placed, Scene, Shape, Tone};
use enginehook_settings::model::{Field, Settings};
use enginehook_settings::profiles::Profile;
use enginehook_settings::untested::{Tried, tried};

use super::{cut, draw_shapes, face, fitted, other_fonts, paint};

fn scene(menu: &Menu, settings: &Settings, live: Option<&[u32]>, status: Option<&str>) -> Scene {
    let mut scene = Scene::default();
    menu_view::build(&MenuView { menu, settings, live, own: live, achievements: Some(&achievements()), status }, &mut scene);
    scene
}

/// The first ones unlocked, found in a save, on their way.
fn achievements() -> Standings {
    let standing = |id: u32| match id % 4 {
        0 => None,
        1 => Some(Standing { percent: 100, unlocked: Some("2026-12-30".into()), found: false }),
        2 => Some(Standing { percent: 100, unlocked: Some("2026-12-30".into()), found: true }),
        _ => Some(Standing { percent: (id * 2) as u8, unlocked: None, found: false }),
    };
    (1..=54).filter_map(|id| Some((id, standing(id)?))).collect()
}

fn opened(settings: &mut Settings, tab: Tab) -> Menu {
    let mut menu = Menu::default();
    menu.key(Key::Menu, settings);
    menu.show(tab);
    menu
}

/// Raw values as this title at Medium would hold them.
fn medium() -> Vec<u32> {
    KNOBS.iter().map(|k| k.kind.bits(1).unwrap_or(0)).collect()
}

/// Every setting of the title away from the tested preset: the rows with the
/// most in them.
fn all_changed() -> Settings {
    let mut settings = Settings::default();
    for index in (0..KNOB_COUNT).filter(|index| KNOBS[*index].state.adjustable()) {
        let other = settings.choices(Field::Title(index)).into_iter().find(|s| s.experimental(index));
        settings = other.unwrap_or(settings);
    }
    for field in [Field::GrassDistance, Field::WorldDistances, Field::Speed(enginehook_settings::speed::SpeedKnob::People), Field::Speed(enginehook_settings::speed::SpeedKnob::Cars)] {
        settings.step(field, true);
        assert!(settings.off_tested(field));
    }
    settings
}

/// The texts of `scene` that do not fit; under a row a reason may be cut, the
/// card below shows all of it.
fn too_long(ink: &mut Ink, scene: &Scene, k: f32) -> Vec<String> {
    let (mut out, mut in_rows) = (Vec::new(), false);
    let marks: Vec<&str> = tried(Field::Profile).into_iter().map(Tried::label).collect();
    for shape in &scene.shapes {
        match shape {
            Shape::Clip(rows) => in_rows = rows.is_some(),
            Shape::Text { most, font, text, .. } if !(in_rows && *font == Font::Small) || marks.contains(&&**text) => {
                if fitted(ink, face(*font, k), text, most * k).1.is_some() {
                    out.push(format!("{text} ({most} units at {k})"));
                }
            }
            _ => {}
        }
    }
    out
}

#[test]
fn every_text_fits_at_every_size() {
    let mut ink = Ink::new().expect("a drawing context");
    let mut wrong = std::collections::BTreeSet::new();
    let (live, changed) = (medium(), all_changed());
    for (output, windows, size) in [((1920, 1080), 1.0, 0.85), ((1920, 1080), 1.0, 1.0), ((2560, 1440), 1.0, 1.0), ((3840, 2160), 1.5, 1.0)] {
        let k = Placed::new(output, windows, size).scale;
        ink.clear();
        for tab in Tab::ALL {
            let mut settings = Settings::default();
            let mut menu = opened(&mut settings, tab);
            if tab == Tab::Advanced {
                menu.key(Key::Last, &mut settings);
                menu.key(Key::Enter, &mut settings);
            }
            for row in 0..menu.rows.len() {
                if let Row::Set(field) = menu.rows[row] {
                    menu.show_field(field);
                    for choice in settings.choices(field) {
                        wrong.extend(too_long(&mut ink, &scene(&menu, &choice, Some(&live), None), k));
                    }
                } else {
                    menu.show_row(row);
                }
                menu.by_pad = row % 2 == 0;
                wrong.extend(too_long(&mut ink, &scene(&menu, &settings, None, None), k));
                wrong.extend(too_long(&mut ink, &scene(&menu, &changed, Some(&live), None), k));
            }
        }
    }
    assert!(wrong.is_empty(), "{} do not fit: {wrong:#?}", wrong.len());
}

/// Every page of the menu in every language at 1920 x 1080: no text is cut
/// (one a little long is drawn smaller), and every character has a glyph.
#[test]
fn every_text_fits_in_every_language() {
    let mut wrong = std::collections::BTreeSet::new();
    let live = medium();
    let changed = all_changed();
    let k = Placed::new((1920, 1080), 1.0, 1.0).scale;
    for lang in enginehook_text::Lang::ALL.into_iter().skip(1) {
        enginehook_text::in_language(lang, || {
            let mut ink = Ink::new().expect("a drawing context");
            ink.prefer(&other_fonts());
            let mut look = |scene: &Scene| {
                wrong.extend(too_long(&mut ink, scene, k).into_iter().map(|what| format!("{}: {what}", lang.code())));
                for shape in &scene.shapes {
                    let Shape::Text { text, .. } = shape else { continue };
                    let blank = text.chars().find(|c| ink.lacks(*c));
                    wrong.extend(blank.map(|c| format!("{}: no glyph for {c:?} of {text}", lang.code())));
                }
            };
            for tab in Tab::ALL {
                let mut settings = Settings::default();
                let mut menu = opened(&mut settings, tab);
                if tab == Tab::Advanced {
                    menu.key(Key::Last, &mut settings);
                    menu.key(Key::Enter, &mut settings);
                }
                for row in 0..menu.rows.len() {
                    match menu.rows[row] {
                        Row::Set(field) => menu.show_field(field),
                        _ => menu.show_row(row),
                    }
                    menu.by_pad = row % 2 == 0;
                    look(&scene(&menu, &settings, Some(&live), None));
                    look(&scene(&menu, &changed, Some(&live), None));
                }
            }
        });
    }
    assert!(wrong.is_empty(), "{} do not fit or do not draw: {wrong:#?}", wrong.len());
}

#[test]
fn a_long_text_is_cut_with_dots_and_a_short_one_stays() {
    let mut ink = Ink::new().expect("a drawing context");
    let face = face(Font::Body, 1.0);
    assert_eq!(cut(&mut ink, face, "Shadows", 200.0), None);
    let short = cut(&mut ink, face, "Shadows of the lamps in the city", 90.0).expect("cut");
    assert!(short.starts_with("Shadows") && short.ends_with("...") && ink.width(face, &short) <= 90.0, "{short}");
}

/// The menu over the scene at `output` on a monitor at `windows` scaling.
fn screen(menu: &Menu, settings: &Settings, output: (u32, u32), windows: f32) -> Vec<u8> {
    let placed = Placed::new(output, windows, settings.text_size());
    let (mut canvas, mut ink, mut pictures) = (Canvas::default(), Ink::new().expect("a drawing context"), Pictures::default());
    draw_shapes(&mut canvas, &mut ink, &mut pictures, &scene(menu, settings, Some(&medium()), None).shapes, placed.size, placed.scale);
    let started = std::time::Instant::now();
    draw_shapes(&mut canvas, &mut ink, &mut pictures, &scene(menu, settings, Some(&medium()), None).shapes, placed.size, placed.scale);
    println!("{output:?}: {:.1} ms a picture, {} x {}", started.elapsed().as_secs_f32() * 1000.0, canvas.width, canvas.height);
    println!("{} KiB of achievement pictures", pictures.bytes() / 1024);
    let (w, h) = (output.0 as usize, output.1 as usize);
    let at = (placed.at.0 as usize, placed.at.1 as usize);
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            // A bright sky with bands, and dark ground: both are hard on text.
            let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
            let band = ((u * 9.0 + v * 14.0).sin() * 0.5 + 0.5) * 0.35;
            let below = if v < 0.55 { [0.55 + band, 0.68 + band * 0.8, 0.80 + band * 0.5] } else { [0.12 + band, 0.14 + band, 0.10 + band * 0.6] };
            let inside = x >= at.0 && y >= at.1 && x - at.0 < canvas.width && y - at.1 < canvas.height;
            let over = if inside { canvas.pixels[(y - at.1) * canvas.width + x - at.0] } else { 0 };
            let keep = 255 - (over >> 24);
            for (i, part) in below.into_iter().enumerate() {
                let below = (part.min(1.0) * 255.0) as u32;
                out.push(((over >> (8 * i) & 0xFF) + below * keep / 255).min(255) as u8);
            }
            out.push(0xFF);
        }
    }
    out
}

/// The share of light of a colour, as WCAG 2.2 counts it.
fn light(colour: [f32; 3]) -> f32 {
    let part = |c: f32| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
    0.2126 * part(colour[0]) + 0.7152 * part(colour[1]) + 0.0722 * part(colour[2])
}

/// `paint` over `below`.
fn over(paint: Paint, below: [f32; 3]) -> [f32; 3] {
    [16, 8, 0].map(|shift| (paint.0 >> shift & 0xFF) as f32 / 255.0).into_iter().zip(below).map(|(c, b)| c * paint.1 + b * (1.0 - paint.1)).collect::<Vec<_>>().try_into().expect("three")
}

/// The words of an action in every look, and its frame against the menu in
/// front of a white picture and a black one: 4.5 to 1 at least, what the Xbox
/// guideline 102 asks of controls and of small letters.
#[test]
fn an_action_stands_out_in_every_look() {
    let apart = |a, b| {
        let (a, b): (f32, f32) = (light(a), light(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    };
    let own = over(Paint(GROUND.0, 1.0), [0.0; 3]);
    for look in [Look::Rest, Look::Focused, Look::Over, Look::Down] {
        let ratio = apart(over(paint(Tone::Text), own), over(paint(Tone::Action(look)), own));
        assert!(ratio >= 4.5, "{look:?}: {ratio}");
    }
    assert!(apart(over(paint(Tone::Warn), own), over(paint(Tone::WarnGround), own)) >= 4.5);
    for behind in [[0.0; 3], [1.0; 3]] {
        let row = over(paint(Tone::Focus), over(paint(Tone::Ground), behind));
        for edge in [Tone::Accent, Tone::Warn] {
            let ratio = apart(over(paint(edge), row), row);
            assert!(ratio >= 4.5, "{edge:?} over {behind:?}: {ratio}");
        }
    }
}

fn first(want: impl Fn(&Knob) -> bool) -> Option<Field> {
    KNOBS.iter().position(want).map(Field::Title)
}

/// Every tab and state at the usual sizes, left in the system's folder for
/// temporary files (`--nocapture` says where).
#[test]
fn the_pictures_are_drawn() {
    let folder = std::env::temp_dir().join("enginehook-menu");
    std::fs::create_dir_all(&folder).expect("a folder");
    let mut states: Vec<(&str, Menu, Settings)> = Vec::new();
    for (name, tab) in ["graphics", "advanced", "display", "overlay", "game", "achievements"].into_iter().zip(Tab::ALL) {
        let mut settings = Settings::default();
        let menu = opened(&mut settings, tab);
        states.push((name, menu, settings));
    }
    let mut settings = Settings::default();
    let mut menu = opened(&mut settings, Tab::Achievements);
    menu.key(Key::Enter, &mut settings);
    states.push(("achievements-ask", menu.clone(), settings.clone()));
    // The button under the mouse, held down, with the focus elsewhere, by pad.
    for (name, hover, down, by_pad, row) in [
        ("achievements-over", Some(Hit::Row(0)), false, false, 0),
        ("achievements-down", Some(Hit::Row(0)), true, false, 0),
        ("achievements-rest", None, false, false, 1),
        ("achievements-pad", None, false, true, 0),
    ] {
        states.push((name, Menu { sure: false, hover, down, by_pad, row, ..menu.clone() }, settings.clone()));
    }
    menu.key(Key::Enter, &mut settings);
    menu.show_row(14);
    states.push(("achievements-shown", menu.clone(), settings.clone()));
    menu.show_row(0);
    states.push(("achievements-cover", menu, settings));
    // A console taken by the pad, then a setting changed by hand.
    // One of the experimental presets, at its top and at its first changed row.
    let mut settings = Settings::default();
    let _ = settings.set_profile(Profile::Ps5Pro);
    let mut menu = opened(&mut settings, Tab::Graphics);
    states.push(("experimental", menu.clone(), settings.clone()));
    if let Some(index) = (0..KNOB_COUNT).find(|index| Page::of(&KNOBS[*index]) == Page::Graphics && settings.experimental(*index)) {
        menu.show_field(Field::Title(index));
        states.push(("experimental-rows", menu, settings));
    }
    if let Some(field) = first(|k| matches!(k.state, State::Unseen(_))) {
        let mut settings = Settings::default();
        let mut menu = opened(&mut settings, Tab::Advanced);
        menu.show_field(field);
        states.push(("unseen", menu, settings));
    }
    let mut settings = Settings::default();
    let _ = settings.set_profile(Profile::Ps5);
    let mut menu = opened(&mut settings, Tab::Graphics);
    menu.by_pad = true;
    states.push(("console-pad", menu.clone(), settings.clone()));
    if let Some(field) = first(|k| Page::of(k) == Page::Graphics && k.state == State::Works) {
        settings.step(field, true);
        menu.show_field(field);
        menu.hover = Some(Hit::More(menu.row));
        states.push(("custom", menu, settings));
    }
    if let Some(field) = first(|k| matches!(k.state, State::Elsewhere(..))) {
        let mut settings = Settings::default();
        let mut menu = opened(&mut settings, Tab::Advanced);
        menu.show_field(field);
        states.push(("elsewhere", menu, settings));
    }
    let mut settings = Settings::default();
    let mut menu = opened(&mut settings, Tab::Advanced);
    settings.step(Field::Effect(Effect::HeatHaze), true);
    menu.show_field(Field::Effect(Effect::HeatHaze));
    states.push(("screen-effects", menu, settings));
    let mut settings = Settings::default();
    let mut menu = opened(&mut settings, Tab::Graphics);
    while menu.focused() != Some(Row::Button(Action::GiveBack)) {
        menu.key(Key::Down, &mut settings);
    }
    menu.key(Key::Enter, &mut settings);
    states.push(("reset-sure", menu.clone(), settings.clone()));
    menu.show(Tab::Advanced);
    menu.key(Key::Last, &mut settings);
    assert_eq!(menu.focused(), Some(Row::Button(Action::Unsupported)));
    menu.key(Key::Enter, &mut settings);
    menu.by_pad = true;
    menu.key(Key::Down, &mut settings);
    states.push(("advanced-unsupported", menu, settings));
    for (state, menu, settings) in &states {
        for (name, output, windows) in [("1080p", (1920, 1080), 1.0), ("1440p", (2560, 1440), 1.0), ("4k-150", (3840, 2160), 1.5)] {
            let picture = enginehook_contract::screen::png(&screen(menu, settings, output, windows), output.0, output.1);
            std::fs::write(folder.join(format!("menu-{state}-{name}.png")), picture).expect("the picture is written");
        }
    }
    println!("pictures: {}", folder.display());
}
