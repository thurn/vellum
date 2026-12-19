//! A game controller's events, named by the controller's layout rather than any maker's labels.
//!
//! Both desktop hosts produce them with the controller reader (`vellum_gamepad`), and the
//! client's crates take them through `kit_ui::input`, which re-exports them. The crate is plain
//! data: it reads no device and no clock.

/// Whether a navigation action's key or button went down, repeats while held, or came up. The
/// host repeats a held one on its own timer, since the client reads no clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavPhase {
    Down,
    Repeat,
    Up,
}

/// A game controller event, as the desktop host reads it before the client's bindings map it
/// to a navigation action.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PadEvent {
    /// A button went down.
    Down(PadButton),
    /// A button came up.
    Up(PadButton),
    /// The d-pad or the left stick was pushed in a direction, repeats while held there, or was
    /// let go. The host turns stick positions into directions with a dead zone.
    Move(PadMove),
    /// The right stick, which scrolls: logical points to scroll, positive toward the end. The
    /// host works it out from how far the stick is pushed and the time since its last scroll
    /// event, since the client reads no clock.
    Scroll(f32),
    /// A controller was connected.
    Connected,
    /// The controller was disconnected: the client releases anything held by its buttons.
    Disconnected,
}

/// A controller button, named by its position rather than its label, which differs between
/// makers (the south button is A on one and Cross on another).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadButton {
    South,
    East,
    West,
    North,
    LeftShoulder,
    RightShoulder,
    LeftTrigger,
    RightTrigger,
    Start,
    Select,
    DPadUp,
    DPadDown,
    DPadLeft,
    DPadRight,
    /// Pressing a stick in.
    LeftStick,
    RightStick,
}

impl PadButton {
    /// Every button, in the order `kit_base::data::input::BUTTONS` lists their names.
    pub const ALL: [Self; 16] = [
        Self::South,
        Self::East,
        Self::West,
        Self::North,
        Self::LeftShoulder,
        Self::RightShoulder,
        Self::LeftTrigger,
        Self::RightTrigger,
        Self::Start,
        Self::Select,
        Self::DPadUp,
        Self::DPadDown,
        Self::DPadLeft,
        Self::DPadRight,
        Self::LeftStick,
        Self::RightStick,
    ];

    /// The name a binding gives the button, by its position: `south`, `left_shoulder` and so on.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::South => "south",
            Self::East => "east",
            Self::West => "west",
            Self::North => "north",
            Self::LeftShoulder => "left_shoulder",
            Self::RightShoulder => "right_shoulder",
            Self::LeftTrigger => "left_trigger",
            Self::RightTrigger => "right_trigger",
            Self::Start => "start",
            Self::Select => "select",
            Self::DPadUp => "dpad_up",
            Self::DPadDown => "dpad_down",
            Self::DPadLeft => "dpad_left",
            Self::DPadRight => "dpad_right",
            Self::LeftStick => "left_stick",
            Self::RightStick => "right_stick",
        }
    }
}

/// A direction from the d-pad or the left stick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PadMove {
    pub stick: PadStick,
    pub direction: PadDirection,
    pub phase: NavPhase,
}

/// What gave a direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadStick {
    DPad,
    LeftStick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadDirection {
    Up,
    Down,
    Left,
    Right,
}
