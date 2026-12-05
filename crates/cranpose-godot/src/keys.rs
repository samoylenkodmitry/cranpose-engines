use cranpose::prelude::{Key as CranposeKey, KeyEvent, KeyEventType, Modifiers};
use godot::{
    classes::InputEventKey,
    global::{Key, KeyLocation},
    obj::Gd,
};

const KEYS: [(Key, CranposeKey); 74] = [
    (Key::A, CranposeKey::A),
    (Key::B, CranposeKey::B),
    (Key::C, CranposeKey::C),
    (Key::D, CranposeKey::D),
    (Key::E, CranposeKey::E),
    (Key::F, CranposeKey::F),
    (Key::G, CranposeKey::G),
    (Key::H, CranposeKey::H),
    (Key::I, CranposeKey::I),
    (Key::J, CranposeKey::J),
    (Key::K, CranposeKey::K),
    (Key::L, CranposeKey::L),
    (Key::M, CranposeKey::M),
    (Key::N, CranposeKey::N),
    (Key::O, CranposeKey::O),
    (Key::P, CranposeKey::P),
    (Key::Q, CranposeKey::Q),
    (Key::R, CranposeKey::R),
    (Key::S, CranposeKey::S),
    (Key::T, CranposeKey::T),
    (Key::U, CranposeKey::U),
    (Key::V, CranposeKey::V),
    (Key::W, CranposeKey::W),
    (Key::X, CranposeKey::X),
    (Key::Y, CranposeKey::Y),
    (Key::Z, CranposeKey::Z),
    (Key::KEY_0, CranposeKey::Zero),
    (Key::KEY_1, CranposeKey::One),
    (Key::KEY_2, CranposeKey::Two),
    (Key::KEY_3, CranposeKey::Three),
    (Key::KEY_4, CranposeKey::Four),
    (Key::KEY_5, CranposeKey::Five),
    (Key::KEY_6, CranposeKey::Six),
    (Key::KEY_7, CranposeKey::Seven),
    (Key::KEY_8, CranposeKey::Eight),
    (Key::KEY_9, CranposeKey::Nine),
    (Key::F1, CranposeKey::F1),
    (Key::F2, CranposeKey::F2),
    (Key::F3, CranposeKey::F3),
    (Key::F4, CranposeKey::F4),
    (Key::F5, CranposeKey::F5),
    (Key::F6, CranposeKey::F6),
    (Key::F7, CranposeKey::F7),
    (Key::F8, CranposeKey::F8),
    (Key::F9, CranposeKey::F9),
    (Key::F10, CranposeKey::F10),
    (Key::F11, CranposeKey::F11),
    (Key::F12, CranposeKey::F12),
    (Key::UP, CranposeKey::DirectionUp),
    (Key::DOWN, CranposeKey::DirectionDown),
    (Key::LEFT, CranposeKey::DirectionLeft),
    (Key::RIGHT, CranposeKey::DirectionRight),
    (Key::HOME, CranposeKey::MoveHome),
    (Key::END, CranposeKey::MoveEnd),
    (Key::PAGEUP, CranposeKey::PageUp),
    (Key::PAGEDOWN, CranposeKey::PageDown),
    (Key::BACKSPACE, CranposeKey::Backspace),
    (Key::DELETE, CranposeKey::Delete),
    (Key::ENTER, CranposeKey::Enter),
    (Key::KP_ENTER, CranposeKey::NumPadEnter),
    (Key::TAB, CranposeKey::Tab),
    (Key::SPACE, CranposeKey::Spacebar),
    (Key::ESCAPE, CranposeKey::Escape),
    (Key::MINUS, CranposeKey::Minus),
    (Key::EQUAL, CranposeKey::Equals),
    (Key::BRACKETLEFT, CranposeKey::LeftBracket),
    (Key::BRACKETRIGHT, CranposeKey::RightBracket),
    (Key::BACKSLASH, CranposeKey::Backslash),
    (Key::SEMICOLON, CranposeKey::Semicolon),
    (Key::APOSTROPHE, CranposeKey::Apostrophe),
    (Key::COMMA, CranposeKey::Comma),
    (Key::PERIOD, CranposeKey::Period),
    (Key::SLASH, CranposeKey::Slash),
    (Key::QUOTELEFT, CranposeKey::Grave),
];

// Cranpose's form of a Godot key event: the physical key, the text it
// types, and the modifiers held.
pub(crate) fn key_event(key: &Gd<InputEventKey>) -> KeyEvent {
    let right = key.get_location() == KeyLocation::RIGHT;
    let code = match key.get_physical_keycode() {
        Key::SHIFT if right => CranposeKey::ShiftRight,
        Key::SHIFT => CranposeKey::ShiftLeft,
        Key::CTRL if right => CranposeKey::CtrlRight,
        Key::CTRL => CranposeKey::CtrlLeft,
        Key::ALT if right => CranposeKey::AltRight,
        Key::ALT => CranposeKey::AltLeft,
        Key::META if right => CranposeKey::MetaRight,
        Key::META => CranposeKey::MetaLeft,
        physical => KEYS
            .iter()
            .find(|(godot, _)| *godot == physical)
            .map_or(CranposeKey::Unknown, |(_, code)| *code),
    };
    let (kind, text) = if key.is_pressed() {
        let text = char::from_u32(key.get_unicode())
            .filter(|typed| !typed.is_control())
            .map(String::from)
            .unwrap_or_default();
        (KeyEventType::KeyDown, text)
    } else {
        (KeyEventType::KeyUp, String::new())
    };
    let modifiers = Modifiers {
        shift: key.is_shift_pressed(),
        ctrl: key.is_ctrl_pressed(),
        alt: key.is_alt_pressed(),
        meta: key.is_meta_pressed(),
    };
    KeyEvent::new(code, text, modifiers, kind)
}
