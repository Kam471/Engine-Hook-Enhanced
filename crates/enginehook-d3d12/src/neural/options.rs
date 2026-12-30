//! `neural.ini` beside the program: how strongly the model works. It is on or
//! off in the F10 menu. Read each time it is switched on; without the file the
//! values are NVIDIA's own full strength.

/// The file's name.
pub const FILE: &str = "neural.ini";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    pub neural_intensity: f32,
    pub neural_tone: f32,
    pub neural_structure: f32,
    /// How much of its change in colour counts.
    pub neural_colour: f32,
    /// The part of the picture's size the model works at.
    pub neural_scale: f32,
}

impl Default for Options {
    fn default() -> Self {
        Options { neural_intensity: 1.0, neural_tone: 1.0, neural_structure: 1.0, neural_colour: 1.0, neural_scale: 1.0 }
    }
}

fn part(value: &str, least: f32) -> Option<f32> {
    value.parse::<f32>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(least, 1.0))
}

/// The file's options, and what in it was not understood.
pub fn parse(text: &str) -> (Options, Vec<String>) {
    let (mut o, mut wrong) = (Options::default(), Vec::new());
    for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if line.is_empty() || line.starts_with(['#', ';', '[']) {
            continue;
        }
        let taken = line.split_once('=').and_then(|(key, value)| {
            let (place, least) = match key.trim().to_ascii_lowercase().as_str() {
                "neural_intensity" => (&mut o.neural_intensity, 0.0),
                "neural_tone" => (&mut o.neural_tone, 0.0),
                "neural_structure" => (&mut o.neural_structure, 0.0),
                "neural_colour" | "neural_color" => (&mut o.neural_colour, 0.0),
                "neural_scale" => (&mut o.neural_scale, 0.25),
                _ => return None,
            };
            *place = part(value.trim(), least)?;
            Some(())
        });
        if taken.is_none() {
            wrong.push(line.to_owned());
        }
    }
    (o, wrong)
}

pub(super) fn read() -> Options {
    let path = std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.join(FILE)));
    let text = path.and_then(|path| std::fs::read(path).ok()).map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
    let (options, wrong) = parse(text.as_deref().unwrap_or_default());
    for line in wrong {
        tracing::warn!(%line, "neural rendering: a line of neural.ini is not understood and left out");
    }
    tracing::info!(file = text.is_some(), ?options, "neural rendering: options");
    options
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_kept_in_bounds_and_what_is_not_understood_is_named() {
        let (o, wrong) = parse("\u{feff}# words\r\n[neural]\r\nneural_intensity = 0.5\r\nneural_scale = 0.1\r\nneural_color=2\r\n");
        assert!(wrong.is_empty());
        assert_eq!(o, Options { neural_intensity: 0.5, neural_scale: 0.25, ..Options::default() });
        let (o, wrong) = parse("nonsense\nneural_tone = NaN\nother = 1");
        assert_eq!((o, wrong.len()), (Options::default(), 3));
    }
}
