//! How strongly the model works: the rows of the F10 menu, asked for with each
//! picture. Full strength is NVIDIA's own.

/// The menu's numbers in percent, in the order of the settings' `NeuralKnob`:
/// all of it, structure, tone, colour, and the size it works at.
pub type Look = [u16; 5];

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

impl From<Look> for Options {
    fn from([intensity, structure, tone, colour, scale]: Look) -> Self {
        let part = |percent: u16, least: u16| f32::from(percent.clamp(least, 100)) / 100.0;
        Options {
            neural_intensity: part(intensity, 0),
            neural_tone: part(tone, 0),
            neural_structure: part(structure, 0),
            neural_colour: part(colour, 0),
            neural_scale: part(scale, 25),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percents_are_parts_and_stay_in_bounds() {
        let full = Options { neural_intensity: 1.0, neural_tone: 1.0, neural_structure: 1.0, neural_colour: 1.0, neural_scale: 1.0 };
        assert_eq!(Options::from([100; 5]), full);
        assert_eq!(Options::from([900; 5]), full);
        let low = Options { neural_intensity: 0.5, neural_structure: 0.25, neural_tone: 0.75, neural_colour: 0.0, neural_scale: 0.25 };
        assert_eq!(Options::from([50, 25, 75, 0, 0]), low);
    }
}
