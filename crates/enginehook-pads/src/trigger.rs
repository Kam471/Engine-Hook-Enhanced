//! What a trigger is to do against the finger, in the pad's terms: ten
//! zones along its travel, each with a strength from 1 to 8 (0: nothing).
//! Whoever orders an effect says it in these three forms; a pad that has
//! the mechanism does it, another does what it can or nothing.

/// The zones of a trigger's travel, from rest to fully pulled.
pub const ZONES: usize = 10;
/// The strongest a zone can be.
pub const STRONGEST: u8 = 8;

/// One of the two triggers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left = 0,
    Right = 1,
}

/// The effect of one trigger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Trigger {
    /// The trigger moves freely.
    #[default]
    Off,
    /// It pushes back, by zone.
    Resistance([u8; ZONES]),
    /// It pushes back from zone `start` (2 to 7) and gives way at `end`
    /// (after `start`, up to 8), like a gun's trigger.
    Weapon { start: u8, end: u8, strength: u8 },
    /// It shakes at `hz`, by zone.
    Vibration { hz: u8, zones: [u8; ZONES] },
}

impl Trigger {
    /// The same effect with every value in the range the pad takes; an
    /// effect that would do nothing is [`Trigger::Off`].
    pub fn tidy(self) -> Trigger {
        let zones = |zones: [u8; ZONES]| zones.map(|strength| strength.min(STRONGEST));
        match self {
            Trigger::Off => Trigger::Off,
            Trigger::Resistance(z) if z == [0; ZONES] => Trigger::Off,
            Trigger::Resistance(z) => Trigger::Resistance(zones(z)),
            Trigger::Weapon { strength: 0, .. } => Trigger::Off,
            Trigger::Weapon { start, end, strength } => {
                let start = start.clamp(2, 7);
                Trigger::Weapon { start, end: end.clamp(start + 1, 8), strength: strength.min(STRONGEST) }
            }
            Trigger::Vibration { hz, zones: z } if hz == 0 || z == [0; ZONES] => Trigger::Off,
            Trigger::Vibration { hz, zones: z } => Trigger::Vibration { hz, zones: zones(z) },
        }
    }

    /// How hard a trigger motor shakes for this effect, of [`u16::MAX`]: the
    /// strongest zone of a vibration. Nothing for the other effects, which a
    /// motor cannot do.
    pub fn shake(self) -> u16 {
        match self.tidy() {
            Trigger::Vibration { zones, .. } => {
                let strongest = zones.into_iter().max().unwrap_or(0);
                (u32::from(strongest) * u32::from(u16::MAX) / u32::from(STRONGEST)) as u16
            }
            _ => 0,
        }
    }

    /// In one word, for a mailbox: the form in the low two bits, then four
    /// bits a zone, then the hertz. Only a tidy effect comes back the same.
    pub(crate) fn packed(self) -> u64 {
        let nibbles = |zones: [u8; ZONES]| {
            zones.iter().enumerate().fold(0u64, |all, (zone, &strength)| all | u64::from(strength & 0xF) << (2 + 4 * zone))
        };
        match self {
            Trigger::Off => 0,
            Trigger::Resistance(zones) => 1 | nibbles(zones),
            Trigger::Weapon { start, end, strength } => {
                2 | u64::from(start & 0xF) << 2 | u64::from(end & 0xF) << 6 | u64::from(strength & 0xF) << 10
            }
            Trigger::Vibration { hz, zones } => 3 | nibbles(zones) | u64::from(hz) << 42,
        }
    }

    pub(crate) fn unpacked(packed: u64) -> Trigger {
        let nibble = |at: usize| (packed >> at & 0xF) as u8;
        let zones = || std::array::from_fn(|zone| nibble(2 + 4 * zone));
        match packed & 3 {
            1 => Trigger::Resistance(zones()),
            2 => Trigger::Weapon { start: nibble(2), end: nibble(6), strength: nibble(10) },
            3 => Trigger::Vibration { hz: (packed >> 42) as u8, zones: zones() },
            _ => Trigger::Off,
        }
    }
}

/// How hard the title's trigger effects are allowed to push. Mirrors
/// Tequila's `LARP_DS_TRIGGER_STRENGTH`: `Strong` is the title's own effect,
/// `Medium` and `Weak` soften it, and `Off` releases the triggers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Strength {
    #[default]
    Strong,
    Medium,
    Weak,
    Off,
}

impl Strength {
    pub fn parse(raw: Option<&str>) -> Self {
        let Some(value) = raw.map(str::trim) else {
            return Self::Strong;
        };
        if value.eq_ignore_ascii_case("off")
            || value == "0"
            || value.eq_ignore_ascii_case("false")
            || value.eq_ignore_ascii_case("none")
        {
            return Self::Off;
        }
        if value.eq_ignore_ascii_case("weak") || value.eq_ignore_ascii_case("low") {
            return Self::Weak;
        }
        if value.eq_ignore_ascii_case("medium") || value.eq_ignore_ascii_case("mid") {
            return Self::Medium;
        }
        Self::Strong
    }

    fn scale(self, strength: u8) -> u8 {
        let s = u16::from(strength.clamp(1, STRONGEST));
        match self {
            Self::Strong => s,
            Self::Medium => (s * 2 + 1) / 3,
            Self::Weak => (s + 1) / 3,
            Self::Off => 0,
        }
        .clamp(1, u16::from(STRONGEST)) as u8
    }
}

/// Extra steps above the title's effect, as Tequila's
/// `LARP_DS_TRIGGER_BOOST` takes them: `0` to `10` steps, `11` to `20` in
/// its menu scale, `max` or `full` for all ten; anything else is none.
pub fn parse_boost(raw: Option<&str>) -> u8 {
    let Some(value) = raw.map(str::trim).filter(|v| !v.is_empty()) else {
        return 0;
    };
    if value.eq_ignore_ascii_case("max") || value.eq_ignore_ascii_case("full") {
        return 10;
    }
    match value.parse::<u8>() {
        Ok(n @ 0..=10) => n,
        Ok(n @ 11..=20) => n - 10,
        _ => 0,
    }
}

/// How much of each zone's room to add at `step` (0 to 10), all of it at
/// 10: the effect gets `step` tenths of its room (rounded), or one more per
/// step where it has less than ten; one at a time to the zone furthest
/// behind its share, the lower zone first. Ported from Tequila
/// (`ps5_trigger.rs`), so no zone ever goes down from one level to the next.
fn spread(room: &[u8], step: u8) -> Vec<u8> {
    let total: u32 = room.iter().map(|&r| u32::from(r)).sum();
    let step = u32::from(step.min(10));
    let add = if total >= 10 { (total * step + 5) / 10 } else { step.min(total) };
    let mut given = vec![0u8; room.len()];
    for _ in 0..add {
        let next = (0..room.len()).filter(|&i| given[i] < room[i]).min_by(|&a, &b| {
            let behind = |x: usize, y: usize| (u32::from(given[x]) + 1) * u32::from(room[y]);
            behind(a, b).cmp(&behind(b, a)).then(a.cmp(&b))
        });
        match next {
            Some(i) => given[i] += 1,
            None => break,
        }
    }
    given
}

impl Trigger {
    /// The effect with Tequila's trigger strength and boost applied. `Off`
    /// strength releases the trigger; `Strong` leaves the title's values
    /// alone unless `boost` is above zero. Resistance and weapon effects may
    /// use all eight levels; vibration rises at half that rate so it stays
    /// gentle, with its frequency kept.
    pub fn with_feel(self, strength: Strength, boost: u8) -> Trigger {
        let effect = self.tidy();
        if strength == Strength::Off || effect == Trigger::Off {
            return Trigger::Off;
        }
        let boost = if strength == Strength::Strong { boost.min(10) } else { 0 };
        let scaled = |s: u8| if strength == Strength::Strong { s } else { strength.scale(s) };
        let raised = |base: &[u8], vibration: bool| -> Vec<u8> {
            let room: Vec<u8> = base
                .iter()
                .map(|&s| {
                    let free = STRONGEST.saturating_sub(s);
                    if vibration { free.div_ceil(2) } else { free }
                })
                .collect();
            base.iter()
                .zip(spread(&room, boost))
                .map(|(&s, add)| (s + add).min(STRONGEST))
                .collect()
        };
        match effect {
            Trigger::Off => Trigger::Off,
            Trigger::Resistance(zones) => {
                let active = zones.iter().copied().filter(|&s| s > 0).collect::<Vec<_>>();
                let base = active.iter().map(|&s| scaled(s)).collect::<Vec<_>>();
                let next = raised(&base, false);
                let mut next = next.into_iter();
                Trigger::Resistance(zones.map(|s| if s > 0 { next.next().unwrap_or(s) } else { 0 })).tidy()
            }
            Trigger::Weapon { start, end, strength: s } => {
                let base = [scaled(s)];
                let next = raised(&base, false)[0];
                Trigger::Weapon { start, end, strength: next }.tidy()
            }
            Trigger::Vibration { hz, zones } => {
                let active = zones.iter().copied().filter(|&s| s > 0).collect::<Vec<_>>();
                let base = active.iter().map(|&s| scaled(s)).collect::<Vec<_>>();
                let next = raised(&base, true);
                let mut next = next.into_iter();
                Trigger::Vibration {
                    hz,
                    zones: zones.map(|s| if s > 0 { next.next().unwrap_or(s) } else { 0 }),
                }
                .tidy()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_effect_is_brought_into_the_pads_ranges_and_nothing_is_off() {
        assert_eq!(Trigger::Resistance([0; ZONES]).tidy(), Trigger::Off);
        assert_eq!(Trigger::Resistance([9; ZONES]).tidy(), Trigger::Resistance([8; ZONES]));
        assert_eq!(Trigger::Weapon { start: 0, end: 0, strength: 20 }.tidy(), Trigger::Weapon { start: 2, end: 3, strength: 8 });
        assert_eq!(Trigger::Weapon { start: 9, end: 9, strength: 1 }.tidy(), Trigger::Weapon { start: 7, end: 8, strength: 1 });
        assert_eq!(Trigger::Weapon { start: 2, end: 6, strength: 0 }.tidy(), Trigger::Off);
        assert_eq!(Trigger::Vibration { hz: 0, zones: [8; ZONES] }.tidy(), Trigger::Off);
        assert_eq!(Trigger::Vibration { hz: 30, zones: [0; ZONES] }.tidy(), Trigger::Off);
    }

    #[test]
    fn a_tidy_effect_comes_back_from_its_word() {
        let mut zones = [0; ZONES];
        zones[7] = 2;
        zones[9] = 8;
        for effect in [
            Trigger::Off,
            Trigger::Resistance(zones),
            Trigger::Resistance([8; ZONES]),
            Trigger::Weapon { start: 2, end: 6, strength: 8 },
            Trigger::Weapon { start: 7, end: 8, strength: 1 },
            Trigger::Vibration { hz: 255, zones },
            Trigger::Vibration { hz: 1, zones: [8; ZONES] },
        ] {
            assert_eq!(Trigger::unpacked(effect.packed()), effect);
        }
    }

    #[test]
    fn only_a_vibration_shakes_a_trigger_motor() {
        let mut zones = [0; ZONES];
        zones[3] = 4;
        assert_eq!(Trigger::Vibration { hz: 40, zones }.shake(), u16::MAX / 2);
        assert_eq!(Trigger::Vibration { hz: 40, zones: [8; ZONES] }.shake(), u16::MAX);
        assert_eq!(Trigger::Resistance([8; ZONES]).shake(), 0);
        assert_eq!(Trigger::Weapon { start: 2, end: 6, strength: 8 }.shake(), 0);
        assert_eq!(Trigger::Off.shake(), 0);
    }

    #[test]
    fn the_trigger_strength_setting_reads_tequilas_words() {
        assert_eq!(Strength::parse(None), Strength::Strong);
        assert_eq!(Strength::parse(Some("strong")), Strength::Strong);
        assert_eq!(Strength::parse(Some(" moderate ")), Strength::Strong);
        for word in ["medium", " MID "] {
            assert_eq!(Strength::parse(Some(word)), Strength::Medium, "{word}");
        }
        for word in ["weak", " LOW "] {
            assert_eq!(Strength::parse(Some(word)), Strength::Weak, "{word}");
        }
        for word in ["off", "0", "false", "none"] {
            assert_eq!(Strength::parse(Some(word)), Strength::Off, "{word}");
        }
        assert_eq!(parse_boost(None), 0);
        assert_eq!(parse_boost(Some("max")), 10);
        assert_eq!(parse_boost(Some(" full ")), 10);
        assert_eq!(parse_boost(Some("0")), 0);
        assert_eq!(parse_boost(Some("10")), 10);
        assert_eq!(parse_boost(Some("11")), 1);
        assert_eq!(parse_boost(Some("20")), 10);
        for bad in ["", "21", "-1", "lots"] {
            assert_eq!(parse_boost(Some(bad)), 0, "{bad}");
        }
    }

    #[test]
    fn strength_softens_every_active_zone_without_switching_it_off() {
        let zones = [1, 2, 3, 4, 5, 6, 7, 8, 0, 0];
        let medium = Trigger::Resistance(zones).with_feel(Strength::Medium, 10);
        assert_eq!(medium, Trigger::Resistance([1, 1, 2, 3, 3, 4, 5, 5, 0, 0]));
        let weak = Trigger::Resistance(zones).with_feel(Strength::Weak, 0);
        assert_eq!(weak, Trigger::Resistance([1, 1, 1, 1, 2, 2, 2, 3, 0, 0]));
        assert_eq!(Trigger::Resistance(zones).with_feel(Strength::Strong, 0), Trigger::Resistance(zones));
        assert_eq!(Trigger::Resistance(zones).with_feel(Strength::Off, 10), Trigger::Off);
        assert_eq!(
            Trigger::Weapon { start: 2, end: 6, strength: 8 }.with_feel(Strength::Medium, 0),
            Trigger::Weapon { start: 2, end: 6, strength: 5 }
        );
        assert_eq!(
            Trigger::Weapon { start: 2, end: 6, strength: 8 }.with_feel(Strength::Off, 0),
            Trigger::Off
        );
    }

    #[test]
    fn boost_raises_the_title_effect_towards_full_without_moving_free_zones() {
        let zones = [1, 0, 5, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(
            Trigger::Resistance(zones).with_feel(Strength::Strong, 10),
            Trigger::Resistance([8, 0, 8, 0, 0, 0, 0, 0, 0, 0])
        );
        assert_eq!(
            Trigger::Weapon { start: 2, end: 6, strength: 2 }.with_feel(Strength::Strong, 5),
            Trigger::Weapon { start: 2, end: 6, strength: 7 }
        );
        assert_eq!(
            Trigger::Weapon { start: 2, end: 6, strength: 2 }.with_feel(Strength::Strong, 10),
            Trigger::Weapon { start: 2, end: 6, strength: 8 }
        );
        let mut vibration = [0; ZONES];
        vibration[4] = 4;
        assert_eq!(
            Trigger::Vibration { hz: 40, zones: vibration }.with_feel(Strength::Strong, 10),
            Trigger::Vibration { hz: 40, zones: [0, 0, 0, 0, 6, 0, 0, 0, 0, 0] }
        );
        assert_eq!(
            Trigger::Vibration { hz: 40, zones: vibration }.with_feel(Strength::Medium, 10),
            Trigger::Vibration { hz: 40, zones: [0, 0, 0, 0, 3, 0, 0, 0, 0, 0] }
        );
        assert_eq!(Trigger::Resistance([8; ZONES]).with_feel(Strength::Strong, 10), Trigger::Resistance([8; ZONES]));
    }
}
