//! Prepare a desktop renderer without borrowing the active window or presenting to it.

use super::{Input, Insets, NativeSurface, Output, Renderer, State, Target, Tier, surface_input};

impl NativeSurface {
    /// Draws Start on a texture with the same device and pipelines that will
    /// present it. No tick, platform request or music is delivered while staging.
    pub fn stage(&mut self, width: u32, height: u32, scale: f32, tier: Tier) -> Result<(), String> {
        let State::Waiting(waiting) = &self.state else {
            return Err("the client already has a renderer".into());
        };
        let renderer = Renderer::staging(waiting.0.data().lighting)?;
        let target = Target::offscreen(&renderer, width, height);
        let State::Waiting(waiting) = std::mem::replace(&mut self.state, State::Moving) else {
            unreachable!();
        };
        self.setup = None;
        self.automatic = tier;
        let size = surface_input(width, height, scale, Insets::default());
        let opening = self.opening(width, height, scale);
        self.open(*waiting, renderer, Output::Target(target), (size, opening));
        let State::Running(running) = &mut self.state else {
            unreachable!()
        };
        // The session sends the agent list that opens Start while the GPU
        // starts up. Process it before compiling the menu pipelines.
        for input in self.receiver.try_iter() {
            running.frames.handle(input);
        }
        running.frames.warm_up(&mut running.screen);
        let renderer = &mut running.screen.renderer;
        renderer.finish();
        if renderer.fault().is_some() {
            return Err("the GPU failed to draw the staging frame".into());
        }
        Ok(())
    }

    /// Allows the new feed to claim the process's console endpoint.
    pub fn retired(&mut self) {
        if let State::Running(running) = &mut self.state {
            running.frames.feed().retired(self.inbox.clone());
        }
    }

    /// Applies the handoff before the first display tick, including the feed's music.
    pub fn activate(&mut self, handoff: &serde_json::Value) {
        let State::Running(running) = &mut self.state else {
            return;
        };
        let frames = &mut running.frames;
        frames.client().apply_handoff(handoff);
        if let Some(input) = frames.feed().activate(handoff) {
            frames.handle(input);
        }
        frames.handle(Input::Nudge);
    }
}
