//! The binding a key press makes, as the Settings sheet's Input section writes it when the player
//! rebinds an action to a key.

use kit_ui::input::{Key, KeyCode};

/// The binding a press of `key` makes, written for the Mac if `mac` as the web writes one
/// (`bindingFor`): the modifiers held, in the order Cmd (Meta elsewhere), Ctrl, Option (Alt),
/// Shift, then the key's name. `None` for a key that has no name in a binding, such as a
/// modifier alone.
#[must_use]
pub fn binding_for(key: &Key, mac: bool) -> Option<String> {
    let name = key_name(key.code, mac)?;
    let held = key.modifiers;
    let parts = [
        (held.command, if mac { "Cmd" } else { "Meta" }),
        (held.control, "Ctrl"),
        (held.alt, if mac { "Option" } else { "Alt" }),
        (held.shift, "Shift"),
    ];
    let mut words: Vec<&str> = (parts.iter())
        .filter(|(on, _)| *on)
        .map(|(_, word)| *word)
        .collect();
    words.push(name);
    Some(words.join("+"))
}

/// The name a binding gives the physical key `code` (`nameFor` in shortcuts.ts): its letter
/// or digit, `F1` to `F12`, or the name `Chord::parse` reads back as that key.
fn key_name(code: KeyCode, mac: bool) -> Option<&'static str> {
    use KeyCode::{
        A, ArrowDown, ArrowLeft, ArrowRight, ArrowUp, B, Back, Backslash, Backspace, BracketLeft,
        BracketRight, C, Comma, Control, D, Delete, Digit0, Digit1, Digit2, Digit3, Digit4, Digit5,
        Digit6, Digit7, Digit8, Digit9, E, End, Enter, Equal, Escape, F, F1, F2, F3, F4, F5, F6,
        F7, F8, F9, F10, F11, F12, G, H, Home, I, J, K, L, M, Minus, N, O, P, PageDown, PageUp,
        Period, Q, R, S, Slash, Space, T, Tab, U, V, W, X, Y, Z,
    };
    use KeyCode::{
        Alt, Backquote, Command, Insert, Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5,
        Numpad6, Numpad7, Numpad8, Numpad9, NumpadAdd, NumpadDecimal, NumpadDivide, NumpadMultiply,
        NumpadSubtract, Quote, Semicolon, Shift,
    };
    Some(match code {
        A => "A",
        B => "B",
        C => "C",
        D => "D",
        E => "E",
        F => "F",
        G => "G",
        H => "H",
        I => "I",
        J => "J",
        K => "K",
        L => "L",
        M => "M",
        N => "N",
        O => "O",
        P => "P",
        Q => "Q",
        R => "R",
        S => "S",
        T => "T",
        U => "U",
        V => "V",
        W => "W",
        X => "X",
        Y => "Y",
        Z => "Z",
        Digit0 => "0",
        Digit1 => "1",
        Digit2 => "2",
        Digit3 => "3",
        Digit4 => "4",
        Digit5 => "5",
        Digit6 => "6",
        Digit7 => "7",
        Digit8 => "8",
        Digit9 => "9",
        F1 => "F1",
        F2 => "F2",
        F3 => "F3",
        F4 => "F4",
        F5 => "F5",
        F6 => "F6",
        F7 => "F7",
        F8 => "F8",
        F9 => "F9",
        F10 => "F10",
        F11 => "F11",
        F12 => "F12",
        Space => "Space",
        Tab => "Tab",
        Escape => "Escape",
        Enter => "Return",
        // The Mac's key labeled Delete is the physical Backspace key.
        Backspace if mac => "Delete",
        Delete if mac => "ForwardDelete",
        Backspace => "Backspace",
        Delete => "Delete",
        ArrowUp => "ArrowUp",
        ArrowDown => "ArrowDown",
        ArrowLeft => "ArrowLeft",
        ArrowRight => "ArrowRight",
        Home => "Home",
        End => "End",
        PageUp => "PageUp",
        PageDown => "PageDown",
        Minus => "−",
        Equal => "=",
        Comma => ",",
        Period => ".",
        Slash => "/",
        BracketLeft => "[",
        BracketRight => "]",
        Backslash => "\\",
        Semicolon | Quote | Backquote | Insert | Numpad0 | Numpad1 | Numpad2 | Numpad3
        | Numpad4 | Numpad5 | Numpad6 | Numpad7 | Numpad8 | Numpad9 | NumpadAdd
        | NumpadSubtract | NumpadMultiply | NumpadDivide | NumpadDecimal => {
            return extra_key_name(code);
        }
        // The phone's back button has no name in a binding. Nor has a modifier key alone, so
        // that capturing a binding such as `Ctrl+Z` waits for the key pressed with the modifier.
        Back | Control | Shift | Alt | Command => return None,
    })
}

/// The names of the punctuation, Insert and keypad keys that no default binding uses but a
/// player's own bindings can.
fn extra_key_name(code: KeyCode) -> Option<&'static str> {
    use KeyCode::{
        Backquote, Insert, Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7,
        Numpad8, Numpad9, NumpadAdd, NumpadDecimal, NumpadDivide, NumpadMultiply, NumpadSubtract,
        Quote, Semicolon,
    };
    Some(match code {
        Semicolon => ";",
        Quote => "'",
        Backquote => "`",
        Insert => "Insert",
        Numpad0 => "Numpad0",
        Numpad1 => "Numpad1",
        Numpad2 => "Numpad2",
        Numpad3 => "Numpad3",
        Numpad4 => "Numpad4",
        Numpad5 => "Numpad5",
        Numpad6 => "Numpad6",
        Numpad7 => "Numpad7",
        Numpad8 => "Numpad8",
        Numpad9 => "Numpad9",
        NumpadAdd => "NumpadAdd",
        NumpadSubtract => "NumpadSubtract",
        NumpadMultiply => "NumpadMultiply",
        NumpadDivide => "NumpadDivide",
        NumpadDecimal => "NumpadDecimal",
        _ => return None,
    })
}
