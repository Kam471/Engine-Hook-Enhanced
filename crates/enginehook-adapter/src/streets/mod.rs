//! Seam `policy/streets`: how many people and cars there are, and how far cars
//! keep their detail. Six functions of the title's answer with a number each,
//! and each number is multiplied by the player's
//! ([`enginehook_settings::speed`]); at the first value of a row by 1. And what
//! the title lays over the whole picture ([`grain`]).
//!
//! Its places and what is done there are from Darner v2026.12.28.01
//! (`engine/crowds.rs`, `engine/car_detail.rs`, GPL-3.0-or-later), by way of
//! EngineHook Revamped 0.1.3 (`tern_options/streets.rs`).

mod grain;
mod install;
#[cfg(test)]
mod tests;

pub use install::{audit, install, install_table};

/// Seam of the functions.
pub const SEAM: &str = "policy/streets";

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};

use enginehook_d3d12::leave_out;
use enginehook_settings::hub;
use enginehook_settings::speed::SpeedKnob;

const AS_IT_IS: u32 = 1f32.to_bits();

/// Floats: people; the most of them at once, which never becomes more (the
/// title has room for just as many); cars; the distance of their detail.
static PEOPLE: AtomicU32 = AtomicU32::new(AS_IT_IS);
static ROOM: AtomicU32 = AtomicU32::new(AS_IT_IS);
static CARS: AtomicU32 = AtomicU32::new(AS_IT_IS);
static DETAIL: AtomicU32 = AtomicU32::new(AS_IT_IS);

/// Takes the player's numbers.
fn follow() {
    set(hub::speed(SpeedKnob::People), hub::speed(SpeedKnob::Cars), hub::speed(SpeedKnob::CarDetail));
}

fn set(people: f32, cars: f32, detail: f32) {
    for (to, value) in [(&PEOPLE, people), (&ROOM, people.min(1.0)), (&CARS, cars), (&DETAIL, detail)] {
        to.store(value.to_bits(), Relaxed);
    }
}

/// `$ours`: the title's function (what it is given goes through untouched, and
/// it alone changes registers), and its number times `$by`.
macro_rules! times {
    ($($ours:ident, $titles:ident, $by:ident;)*) => {$(
        static $titles: AtomicUsize = AtomicUsize::new(0);
        #[unsafe(naked)]
        extern "system" fn $ours() {
            core::arch::naked_asm!(
                "pushfq",
                "sub rsp, 0x20",
                "call qword ptr [rip + {titles}]",
                "vmulss xmm0, xmm0, dword ptr [rip + {by}]",
                "add rsp, 0x20",
                "popfq",
                "ret",
                titles = sym $titles,
                by = sym $by,
            )
        }
    )*};
}

times! {
    people_at_once, PEOPLE_AT_ONCE, ROOM;
    people, PEOPLE_THERE, PEOPLE;
    people_busy, PEOPLE_BUSY, PEOPLE;
    cars, CARS_THERE, CARS;
    cars_parked, CARS_PARKED, CARS;
    car_detail, CAR_DETAIL, DETAIL;
}

/// [`hub::frame_period_ns`], which the present lane asks every frame: what the
/// title's own work reads of the player's rows is brought up to date there.
pub fn frame_period_ns() -> Option<i64> {
    follow();
    grain::follow(hub::speed(SpeedKnob::FilmGrain) != 0.0);
    let left_out = [(SpeedKnob::WaterLight, leave_out::WATER), (SpeedKnob::FarShadows, leave_out::DISTANT)];
    leave_out::set(left_out.into_iter().filter(|&(knob, _)| hub::speed(knob) == 0.0).fold(0, |all, (_, part)| all | part));
    hub::frame_period_ns()
}

/// How sharp a level the title's samplers take, before it makes them.
pub fn choose_sharpness() {
    use enginehook_d3d12::descriptor::sampler::{LodBias, set_lod_bias};
    use enginehook_settings::speed::{BIAS_LESS, BIAS_NONE};
    let chosen = hub::speed(SpeedKnob::TextureSharpness);
    set_lod_bias(match chosen {
        BIAS_LESS => LodBias::Softer,
        BIAS_NONE => LodBias::Levels(0.0),
        _ => LodBias::Titles,
    });
}
