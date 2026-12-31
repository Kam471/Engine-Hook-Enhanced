//! Which pictures the title's prompts show: the pad's or the keys'.

/// The pictures of `ENGINEHOOK_PROMPTS` and of the devices in use: the pad's
/// and, with keyboard and mouse on, the keys while those were used last.
/// Unset, the pad's are those of the pad in use. `xbox-keys` and `playstation`
/// name one kind, `auto` goes by what is connected, and `xbox` is the title as
/// it is: no keys either. (`xbox-pad` is `xbox-keys` in files of 31 December.)
#[cfg(windows)]
fn pictures(prompts: Option<&str>, controls: Option<&str>, keys: bool) -> PromptChoice {
    let asked = |choice: Option<&str>, name: &str| choice.is_some_and(|c| c.eq_ignore_ascii_case(name));
    let xbox = asked(prompts, "xbox");
    let pad = if asked(controls, "dualsense") || asked(prompts, "playstation") {
        PadPictures::PlayStation
    } else if asked(prompts, "auto") {
        PadPictures::Connected
    } else if xbox || asked(prompts, "xbox-keys") || asked(prompts, "xbox-pad") {
        PadPictures::Xbox
    } else {
        PadPictures::InUse
    };
    PromptChoice { keys: keys && !xbox, pad }
}

#[cfg(windows)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PadPictures {
    /// Those of the pad used last.
    InUse,
    Xbox,
    PlayStation,
    /// PlayStation's while such a pad is connected.
    Connected,
}

#[cfg(windows)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PromptChoice {
    keys: bool,
    pad: PadPictures,
}

/// What the input knows of the devices at a moment.
#[cfg(windows)]
struct Devices {
    keyboard_last: fn() -> bool,
    /// The pad used last bears PlayStation's shapes.
    shapes: fn() -> bool,
    /// A PlayStation pad is connected, used or not.
    playstation_there: fn() -> bool,
}

#[cfg(windows)]
impl PromptChoice {
    fn style(self, devices: &Devices) -> Option<enginehook_game::prompts::Style> {
        use enginehook_game::prompts::Style;
        if self.keys && (devices.keyboard_last)() {
            return Some(Style::KeyCaps);
        }
        let shapes = match self.pad {
            PadPictures::InUse => (devices.shapes)(),
            PadPictures::Xbox => false,
            PadPictures::PlayStation => true,
            PadPictures::Connected => (devices.playstation_there)(),
        };
        shapes.then_some(Style::PlayStation)
    }
}

#[cfg(windows)]
#[cfg(test)]
mod prompt_choice_tests {
    use super::{Devices, PadPictures, PromptChoice, pictures};
    use enginehook_game::prompts::Style;

    const YES: fn() -> bool = || true;
    const NO: fn() -> bool = || false;
    const KEYBOARD: Devices = Devices { keyboard_last: YES, shapes: YES, playstation_there: YES };
    /// The DualSense in hand, and nothing else said of what is connected.
    const DUALSENSE: Devices = Devices { keyboard_last: NO, shapes: YES, playstation_there: NO };
    /// The Xbox pad in hand, a DualSense beside it.
    const XBOX: Devices = Devices { keyboard_last: NO, shapes: NO, playstation_there: YES };

    #[test]
    fn unset_the_pictures_are_those_of_the_device_used_last() {
        for word in [None, Some("no such word")] {
            let normal = pictures(word, None, true);
            assert_eq!(normal.style(&KEYBOARD), Some(Style::KeyCaps));
            assert_eq!(normal.style(&DUALSENSE), Some(Style::PlayStation));
            assert_eq!(normal.style(&XBOX), None, "the title's own");
        }
        let no_keys = pictures(None, None, false);
        assert_eq!(no_keys.style(&KEYBOARD), Some(Style::PlayStation), "keyboard and mouse off");
    }

    #[test]
    fn one_kind_can_be_forced_and_the_keys_still_show() {
        let sony = pictures(Some("PlayStation"), None, true);
        assert_eq!((sony.style(&KEYBOARD), sony.style(&XBOX)), (Some(Style::KeyCaps), Some(Style::PlayStation)));
        let xbox = pictures(Some("xbox-keys"), None, true);
        assert_eq!((xbox.style(&KEYBOARD), xbox.style(&DUALSENSE)), (Some(Style::KeyCaps), None));
        assert_eq!(pictures(None, Some("dualsense"), false).style(&XBOX), Some(Style::PlayStation));
    }

    #[test]
    fn the_older_words_keep_their_meaning() {
        let auto = pictures(Some("auto"), None, false);
        assert_eq!((auto.style(&XBOX), auto.style(&DUALSENSE)), (Some(Style::PlayStation), None), "what is connected");
        let xbox = pictures(Some("Xbox"), None, true);
        assert_eq!(xbox, PromptChoice { keys: false, pad: PadPictures::Xbox });
        assert_eq!(xbox.style(&KEYBOARD), None);
    }
}

#[cfg(windows)]
pub(super) fn live_prompts(image: &enginehook_loader::LoadedImage, build: Option<&enginehook_game::KnownBuild>) {
    use enginehook_game::prompts::{hook, shown, use_printed_letters};
    use enginehook_hle::modules::gameinput;
    static CHOICE: std::sync::OnceLock<PromptChoice> = std::sync::OnceLock::new();
    static DEVICES: Devices = Devices {
        keyboard_last: gameinput::keyboard_last,
        shapes: gameinput::pad_has_shapes,
        playstation_there: gameinput::playstation_pad_present,
    };
    let choice = *CHOICE.get_or_init(|| {
        let prompts = std::env::var("ENGINEHOOK_PROMPTS").ok();
        let controls = std::env::var("ENGINEHOOK_CONTROLS").ok();
        pictures(prompts.as_deref(), controls.as_deref(), gameinput::key_prompts())
    });
    if choice == (PromptChoice { keys: false, pad: PadPictures::Xbox }) {
        println!("prompts        gamepad pictures: the title's own");
        return;
    }
    let Some(build) = build else {
        println!("prompts        gamepad pictures: other ones require a known build");
        return;
    };
    if choice.keys {
        use_printed_letters(gameinput::printed_letters());
    }
    let pictures = shown::Pictures {
        playstation: choice.pad != PadPictures::Xbox,
        pick: || CHOICE.get().and_then(|c| c.style(&DEVICES)),
        keys: gameinput::prompt_keys,
        changes: gameinput::prompt_key_changes,
    };
    match unsafe { hook::install(image, build.key_prompts, pictures) } {
        Ok(()) => {
            enginehook_adapter::prompt_icons::answer_with(shown::answer);
            println!("prompts        keys {}, pad {:?}: they follow the device used last", choice.keys, choice.pad);
        }
        Err(refused) => println!("prompts        gamepad pictures: {refused}"),
    }
}
