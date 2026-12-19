//! Maps controller events to the values declared by the C interface.

use crate::ffi::{
    VELLUM_PAD_BUTTON_DOWN, VELLUM_PAD_BUTTON_DPAD_DOWN, VELLUM_PAD_BUTTON_DPAD_LEFT,
    VELLUM_PAD_BUTTON_DPAD_RIGHT, VELLUM_PAD_BUTTON_DPAD_UP, VELLUM_PAD_BUTTON_EAST,
    VELLUM_PAD_BUTTON_LEFT_SHOULDER, VELLUM_PAD_BUTTON_LEFT_STICK, VELLUM_PAD_BUTTON_LEFT_TRIGGER,
    VELLUM_PAD_BUTTON_NORTH, VELLUM_PAD_BUTTON_RIGHT_SHOULDER, VELLUM_PAD_BUTTON_RIGHT_STICK,
    VELLUM_PAD_BUTTON_RIGHT_TRIGGER, VELLUM_PAD_BUTTON_SELECT, VELLUM_PAD_BUTTON_SOUTH,
    VELLUM_PAD_BUTTON_START, VELLUM_PAD_BUTTON_UP, VELLUM_PAD_BUTTON_WEST, VELLUM_PAD_CONNECTED,
    VELLUM_PAD_DIRECTION, VELLUM_PAD_DIRECTION_DOWN, VELLUM_PAD_DIRECTION_LEFT,
    VELLUM_PAD_DIRECTION_RIGHT, VELLUM_PAD_DIRECTION_UP, VELLUM_PAD_DISCONNECTED,
    VELLUM_PAD_PHASE_DOWN, VELLUM_PAD_PHASE_REPEAT, VELLUM_PAD_PHASE_UP, VELLUM_PAD_SCROLL,
    VELLUM_PAD_STICK_DPAD, VELLUM_PAD_STICK_LEFT, VellumPadEvent,
};

use super::{NavPhase, PadButton, PadDirection, PadEvent, PadStick};

impl From<PadEvent> for VellumPadEvent {
    fn from(event: PadEvent) -> Self {
        let mut wire = Self::default();
        wire.kind = match event {
            PadEvent::Down(button) => {
                wire.control = button_code(button);
                VELLUM_PAD_BUTTON_DOWN
            }
            PadEvent::Up(button) => {
                wire.control = button_code(button);
                VELLUM_PAD_BUTTON_UP
            }
            PadEvent::Move(moved) => {
                wire.control = match moved.direction {
                    PadDirection::Up => VELLUM_PAD_DIRECTION_UP,
                    PadDirection::Down => VELLUM_PAD_DIRECTION_DOWN,
                    PadDirection::Left => VELLUM_PAD_DIRECTION_LEFT,
                    PadDirection::Right => VELLUM_PAD_DIRECTION_RIGHT,
                };
                wire.stick = match moved.stick {
                    PadStick::DPad => VELLUM_PAD_STICK_DPAD,
                    PadStick::LeftStick => VELLUM_PAD_STICK_LEFT,
                };
                wire.phase = match moved.phase {
                    NavPhase::Down => VELLUM_PAD_PHASE_DOWN,
                    NavPhase::Repeat => VELLUM_PAD_PHASE_REPEAT,
                    NavPhase::Up => VELLUM_PAD_PHASE_UP,
                };
                VELLUM_PAD_DIRECTION
            }
            PadEvent::Scroll(points) => {
                wire.points = points;
                VELLUM_PAD_SCROLL
            }
            PadEvent::Connected => VELLUM_PAD_CONNECTED,
            PadEvent::Disconnected => VELLUM_PAD_DISCONNECTED,
        };
        wire
    }
}

const fn button_code(button: PadButton) -> u32 {
    match button {
        PadButton::South => VELLUM_PAD_BUTTON_SOUTH,
        PadButton::East => VELLUM_PAD_BUTTON_EAST,
        PadButton::West => VELLUM_PAD_BUTTON_WEST,
        PadButton::North => VELLUM_PAD_BUTTON_NORTH,
        PadButton::LeftShoulder => VELLUM_PAD_BUTTON_LEFT_SHOULDER,
        PadButton::RightShoulder => VELLUM_PAD_BUTTON_RIGHT_SHOULDER,
        PadButton::LeftTrigger => VELLUM_PAD_BUTTON_LEFT_TRIGGER,
        PadButton::RightTrigger => VELLUM_PAD_BUTTON_RIGHT_TRIGGER,
        PadButton::Start => VELLUM_PAD_BUTTON_START,
        PadButton::Select => VELLUM_PAD_BUTTON_SELECT,
        PadButton::DPadUp => VELLUM_PAD_BUTTON_DPAD_UP,
        PadButton::DPadDown => VELLUM_PAD_BUTTON_DPAD_DOWN,
        PadButton::DPadLeft => VELLUM_PAD_BUTTON_DPAD_LEFT,
        PadButton::DPadRight => VELLUM_PAD_BUTTON_DPAD_RIGHT,
        PadButton::LeftStick => VELLUM_PAD_BUTTON_LEFT_STICK,
        PadButton::RightStick => VELLUM_PAD_BUTTON_RIGHT_STICK,
    }
}
