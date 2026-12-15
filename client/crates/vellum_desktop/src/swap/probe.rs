//! In the real-library check each worker must wait for the event thread to
//! deliver input and observe an actual present. Neither wait depends on speed.

use std::sync::mpsc::{self, Receiver, Sender};

use crate::client::Client;
use crate::events::Event;
use crate::ffi::{
    VELLUM_KEY_DOWN, VELLUM_KEY_TAB, VELLUM_KEY_UP, VELLUM_PHASE_MOVE, VELLUM_POINTER_MOUSE,
    VellumKey, VellumPointer,
};

#[derive(Default)]
pub struct Probe {
    enabled: bool,
    held: Option<(&'static str, Sender<()>)>,
    moves: u32,
}

pub(super) struct Gate(Option<Receiver<()>>);

impl Gate {
    pub fn wait(self) {
        if let Some(receiver) = self.0 {
            let _ = receiver.recv();
        }
    }
}

impl Probe {
    pub fn enable(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub(super) fn hold(&mut self, phase: &'static str) -> Gate {
        if !self.enabled {
            return Gate(None);
        }
        let (send, receive) = mpsc::channel();
        self.held = Some((phase, send));
        self.moves = 0;
        Gate(Some(receive))
    }

    pub fn before_frame(&mut self, client: &mut Client) {
        if self.held.is_none() {
            return;
        }
        self.moves += 1;
        if matches!(self.held, Some(("preparation", _))) {
            // Move keyboard focus after the update request. A snapshot taken at
            // request time would lose this input.
            if self.moves == 1 {
                for phase in [VELLUM_KEY_DOWN, VELLUM_KEY_UP] {
                    client.send(Event::Key(VellumKey {
                        code: VELLUM_KEY_TAB,
                        phase,
                        modifiers: 0,
                    }));
                }
            }
            return;
        }
        client.send(Event::Pointer(VellumPointer {
            id: 0,
            kind: VELLUM_POINTER_MOUSE,
            phase: VELLUM_PHASE_MOVE,
            x: 400.0 + (self.moves % 2) as f32,
            y: 400.0,
            button: 0,
            wheel_x: 0.0,
            wheel_y: 0.0,
            modifiers: 0,
        }));
    }

    pub(super) fn after_frame(&mut self, drawn: bool) {
        if drawn
            && self.moves > 0
            && let Some((phase, send)) = self.held.take()
        {
            println!("test-hook: input and present during {phase}");
            let _ = send.send(());
        }
    }

    pub(super) fn cancel(&mut self) {
        self.held = None;
    }
}
