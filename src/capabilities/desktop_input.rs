use super::*;

pub(super) fn agent() -> Result<Enigo> {
    Enigo::new(&InputSettings::default()).map_err(|_| Error::execution())
}
pub(super) fn map_key(s: &str) -> Result<Key> {
    let normalized = crate::keys::normalize(s)?;
    Ok(match normalized.as_str() {
        "ctrl" | "control" => Key::Control,
        "shift" => Key::Shift,
        "alt" => Key::Alt,
        "meta" | "super" | "win" | "windows" => Key::Meta,
        "enter" | "return" => Key::Return,
        "escape" | "esc" => Key::Escape,
        "tab" => Key::Tab,
        "space" => Key::Space,
        "backspace" => Key::Backspace,
        "delete" => Key::Delete,
        #[cfg(any(windows, target_os = "linux"))]
        "insert" => Key::Insert,
        #[cfg(target_os = "macos")]
        "insert" => return Err(unsupported()),
        "capslock" => Key::CapsLock,
        #[cfg(any(windows, target_os = "linux"))]
        "numlock" => Key::Numlock,
        #[cfg(windows)]
        "scrolllock" => Key::Scroll,
        #[cfg(target_os = "linux")]
        "scrolllock" => Key::ScrollLock,
        #[cfg(any(windows, target_os = "linux"))]
        "printscreen" => Key::PrintScr,
        #[cfg(any(windows, target_os = "linux"))]
        "pause" => Key::Pause,
        "numpad0" => Key::Numpad0,
        "numpad1" => Key::Numpad1,
        "numpad2" => Key::Numpad2,
        "numpad3" => Key::Numpad3,
        "numpad4" => Key::Numpad4,
        "numpad5" => Key::Numpad5,
        "numpad6" => Key::Numpad6,
        "numpad7" => Key::Numpad7,
        "numpad8" => Key::Numpad8,
        "numpad9" => Key::Numpad9,

        "home" => Key::Home,
        "end" => Key::End,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        "up" => Key::UpArrow,
        "down" => Key::DownArrow,
        "left" => Key::LeftArrow,
        "right" => Key::RightArrow,
        "f1" => Key::F1,
        "f2" => Key::F2,
        "f3" => Key::F3,
        "f4" => Key::F4,
        "f5" => Key::F5,
        "f6" => Key::F6,
        "f7" => Key::F7,
        "f8" => Key::F8,
        "f9" => Key::F9,
        "f10" => Key::F10,
        "f11" => Key::F11,
        "f12" => Key::F12,
        "f13" => Key::F13,
        "f14" => Key::F14,
        "f15" => Key::F15,
        "f16" => Key::F16,
        "f17" => Key::F17,
        "f18" => Key::F18,
        "f19" => Key::F19,
        "f20" => Key::F20,
        #[cfg(any(windows, target_os = "linux"))]
        "f21" => Key::F21,
        #[cfg(target_os = "macos")]
        "f21" => return Err(unsupported()),
        #[cfg(any(windows, target_os = "linux"))]
        "f22" => Key::F22,
        #[cfg(target_os = "macos")]
        "f22" => return Err(unsupported()),
        #[cfg(any(windows, target_os = "linux"))]
        "f23" => Key::F23,
        #[cfg(target_os = "macos")]
        "f23" => return Err(unsupported()),
        #[cfg(any(windows, target_os = "linux"))]
        "f24" => Key::F24,
        #[cfg(target_os = "macos")]
        "f24" => return Err(unsupported()),

        _ => {
            if s.chars().count() != 1 {
                return Err(Error::invalid());
            }
            Key::Unicode(s.chars().next().ok_or_else(Error::invalid)?)
        }
    })
}

#[cfg(target_os = "macos")]
mod macos_layout {
    use core_foundation::{
        array::CFIndex,
        base::{CFRelease, OSStatus, TCFType, UInt16, UInt32, UInt8},
        data::CFData,
        string::{CFStringRef, UniChar},
    };
    use std::ffi::c_void;

    #[repr(C)]
    struct __TISInputSource {
        _private: [u8; 0],
    }
    type TISInputSourceRef = *const __TISInputSource;

    const NO_DEAD_KEYS: CFIndex = 0;
    const KEY_ACTION_DISPLAY: UInt16 = 3;
    const NO_MODIFIER: UInt32 = 0x100;
    const SHIFT_MODIFIER: UInt32 = 0x20102;

    #[link(name = "Carbon", kind = "framework")]
    unsafe extern "C" {
        fn TISCopyCurrentKeyboardInputSource() -> TISInputSourceRef;
        fn TISCopyCurrentKeyboardLayoutInputSource() -> TISInputSourceRef;
        fn TISCopyCurrentASCIICapableKeyboardLayoutInputSource() -> TISInputSourceRef;
        static kTISPropertyUnicodeKeyLayoutData: CFStringRef;
        fn TISGetInputSourceProperty(
            input_source: TISInputSourceRef,
            property_key: CFStringRef,
        ) -> core_foundation::data::CFDataRef;
        fn UCKeyTranslate(
            key_layout_ptr: *const UInt8,
            virtual_key_code: UInt16,
            key_action: UInt16,
            modifier_key_state: UInt32,
            keyboard_type: UInt32,
            key_translate_options: CFIndex,
            dead_key_state: *mut UInt32,
            max_string_length: CFIndex,
            actual_string_length: *mut CFIndex,
            unicode_string: *mut UniChar,
        ) -> OSStatus;
        fn LMGetKbdType() -> UInt8;
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub(super) struct Keypress {
        pub(super) keycode: u16,
        pub(super) shift: bool,
    }

    pub(super) fn unicode_keypress(character: char) -> Option<Keypress> {
        let target = character.to_string();
        let layout = keyboard_layout()?;
        for keycode in 0..128 {
            for (modifier, shift) in [(NO_MODIFIER, false), (SHIFT_MODIFIER, true)] {
                if keycode_to_string(&layout, keycode, modifier).as_deref() == Some(target.as_str())
                {
                    return Some(Keypress { keycode, shift });
                }
            }
        }
        None
    }

    fn keyboard_layout() -> Option<CFData> {
        let copy_sources: [unsafe extern "C" fn() -> TISInputSourceRef; 3] = [
            TISCopyCurrentKeyboardInputSource,
            TISCopyCurrentKeyboardLayoutInputSource,
            TISCopyCurrentASCIICapableKeyboardLayoutInputSource,
        ];
        for copy_source in copy_sources {
            // SAFETY: each TISCopy function returns either null or a +1 input source. The source is
            // released exactly once below before trying the next source or returning its layout data.
            let source = unsafe { copy_source() };
            if source.is_null() {
                continue;
            }
            // SAFETY: both the input source and the static property key are valid Core Foundation
            // objects for the duration of this call.
            let data_ref =
                unsafe { TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData) };
            let data = if data_ref.is_null() {
                None
            } else {
                // SAFETY: data_ref is non-null and follows the Get rule. `wrap_under_get_rule`
                // retains it before the source that vends it is released.
                Some(unsafe { CFData::wrap_under_get_rule(data_ref) })
            };
            // SAFETY: source is a non-null +1 Core Foundation object returned by the copy function.
            unsafe { CFRelease(source.cast::<c_void>()) };
            if data.is_some() {
                return data;
            }
        }
        None
    }

    fn keycode_to_string(layout: &CFData, keycode: u16, modifier: u32) -> Option<String> {
        let mut dead_key_state = 0;
        let mut chars = [0; 4];
        let mut real_length = 0;
        // SAFETY: layout is a live CFData object whose bytes outlive the call, every output pointer
        // points to writable stack storage of the declared length, and UCKeyTranslate does not retain
        // any of those pointers.
        let status = unsafe {
            UCKeyTranslate(
                layout.bytes().as_ptr(),
                keycode,
                KEY_ACTION_DISPLAY,
                modifier,
                LMGetKbdType() as UInt32,
                NO_DEAD_KEYS,
                &raw mut dead_key_state,
                chars.len() as CFIndex,
                &raw mut real_length,
                chars.as_mut_ptr(),
            )
        };
        if status != 0 || real_length == 0 {
            return None;
        }
        String::from_utf16(&chars[..real_length as usize]).ok()
    }
}

#[cfg(target_os = "macos")]
fn expand_macos_unicode_chord(
    keys: &[String],
    mut lookup: impl FnMut(char) -> Option<macos_layout::Keypress>,
) -> Result<Vec<Key>> {
    let explicit_shift = keys.iter().any(|key| key == "shift");
    let mut implicit_shift = false;
    let mut expanded = Vec::with_capacity(keys.len() + 1);
    for key in keys {
        if key.chars().count() == 1 {
            let character = key.chars().next().ok_or_else(Error::invalid)?;
            let press = lookup(character).ok_or_else(|| {
                Error::new(
                    ErrorCode::UnsupportedPlatform,
                    "Key is not typeable without unsupported modifiers in the active macOS keyboard layout",
                )
            })?;
            implicit_shift |= press.shift && !explicit_shift;
            expanded.push(Key::Other(u32::from(press.keycode)));
        } else {
            expanded.push(map_key(key)?);
        }
    }
    if implicit_shift {
        expanded.insert(0, Key::Shift);
    }
    Ok(expanded)
}

pub(super) static INPUT_LOCK: Mutex<()> = Mutex::new(());
pub(super) fn key(s: &[String], deadline: Instant) -> Result<Value> {
    let normalized = crate::keys::chord(s)?;
    let s = &normalized;
    #[cfg(target_os = "linux")]
    if input::wayland() {
        return input::keys(s, deadline);
    }
    #[cfg(target_os = "macos")]
    let keys = expand_macos_unicode_chord(s, macos_layout::unicode_keypress)?;
    #[cfg(not(target_os = "macos"))]
    let keys: Vec<_> = s.iter().map(|s| map_key(s)).collect::<Result<_>>()?;
    let mut a = agent()?;
    perform_chord(keys, deadline, |key, direction| {
        a.key(key, direction).map_err(|_| Error::execution())
    })
}
fn perform_chord<K: Copy>(
    keys: Vec<K>,
    deadline: Instant,
    mut send: impl FnMut(K, Direction) -> Result<()>,
) -> Result<Value> {
    let mut pressed = Vec::new();
    let result = (|| {
        for key in keys {
            if Instant::now() >= deadline {
                return Err(Error::new(
                    ErrorCode::ExecutionFailed,
                    "Execution budget exhausted",
                ));
            }
            // Even a failing backend may have partially delivered a press.
            pressed.push(key);
            send(key, Direction::Press)?;
        }
        Ok(json!({}))
    })();
    let mut release_failed = false;
    for key in pressed.into_iter().rev() {
        release_failed |= send(key, Direction::Release).is_err();
    }
    if release_failed {
        return Err(Error::new(
            ErrorCode::ExecutionFailed,
            "Keyboard release failed; check host modifiers",
        ));
    }
    result
}

pub(super) static CLIPBOARD: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);
pub(super) fn clipboard(s: &str) -> Result<Value> {
    let mut slot = CLIPBOARD.lock().unwrap_or_else(|p| p.into_inner());
    if slot.is_none() {
        *slot = Some(arboard::Clipboard::new().map_err(|_| {
            Error::new(
                ErrorCode::ExecutionFailed,
                "Cannot connect to the host clipboard",
            )
        })?);
    }
    slot.as_mut()
        .expect("initialized clipboard")
        .set_text(s.to_owned())
        .map_err(|_| Error::execution())?;
    Ok(json!({}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_function_key_maps_and_failed_press_releases_in_reverse() {
        for n in 1..=20 {
            assert!(map_key(&format!("F{n}")).is_ok());
        }
        for n in 21..=24 {
            if cfg!(target_os = "macos") {
                assert!(map_key(&format!("F{n}")).is_err());
            } else {
                assert!(map_key(&format!("F{n}")).is_ok());
            }
        }
        let mut events = Vec::new();
        let result = perform_chord(
            vec![1, 2, 3],
            Instant::now() + Duration::from_secs(1),
            |key, direction| {
                let press = matches!(direction, Direction::Press);
                events.push((key, press));
                if key == 2 && press {
                    Err(Error::execution())
                } else {
                    Ok(())
                }
            },
        );
        assert!(result.is_err());
        assert_eq!(events, [(1, true), (2, true), (2, false), (1, false)]);
        assert!(perform_chord(
            vec![1],
            Instant::now() - Duration::from_secs(1),
            |_, _| panic!("expired action sent a key")
        )
        .is_err());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_unicode_chords_apply_required_shift_and_reject_untypeable_keys() {
        let lookup = |character| match character {
            '!' => Some(macos_layout::Keypress {
                keycode: 18,
                shift: true,
            }),
            'a' => Some(macos_layout::Keypress {
                keycode: 0,
                shift: false,
            }),
            _ => None,
        };
        assert_eq!(
            expand_macos_unicode_chord(&["!".into()], lookup).unwrap(),
            [Key::Shift, Key::Other(18)]
        );
        assert_eq!(
            expand_macos_unicode_chord(&["shift".into(), "!".into()], lookup).unwrap(),
            [Key::Shift, Key::Other(18)]
        );
        assert!(expand_macos_unicode_chord(&["€".into()], lookup).is_err());
        assert!(macos_layout::unicode_keypress('a').is_some());
        assert!(macos_layout::unicode_keypress('1').is_some());
    }
}
