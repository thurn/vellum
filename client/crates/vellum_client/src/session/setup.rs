//! The one function that builds every app's `Live` session: the standalone `vellum` binary
//! (`app/run.rs`, which `just client play` and the `ui-review` runs start), the library that
//! `Vellum.app` loads (`app/feeds.rs`), and the `SyncSession` that `vellum --autoplay` plays
//! (`sync.rs`). They differ only in the `Setup` each passes. Before they shared it, each chained
//! the `Live` builder calls its own way, so a session feature could work in every automated run
//! and still be missing from the installed app, as hosting and joining a multiplayer game were.

use std::path::PathBuf;
use std::sync::Weak;

use app_client::settings::Settings;
use vellum_host::Inbox;
use vellum_shell::Dirs;
use vellum_telemetry::{Replays, Telemetry};

use super::{Live, ModeFactory};
use crate::multiplayer::connect_iroh;

/// What one app passes to build its `Live`. `Setup::default()` is a session with no data folder,
/// no telemetry and none of the options, as a test or `SyncSession` wants.
#[derive(Clone, Default)]
pub struct Setup {
    /// Resolve a new game's contributions on the session thread.
    pub modes: ModeFactory,
    /// The player's folders, where replays, the ledger and bug reports are kept. None keeps
    /// nothing on disk.
    pub data: Option<Dirs>,
    /// Where each finished game's replay is uploaded (`Live::uploading`).
    pub replays: Option<Replays>,
    /// Safe mode, set after a crash: the session resumes no game and does not calibrate.
    pub recovery: bool,
    /// Agents the start screen offers before the session's own (`Live::offering`).
    pub offered: Vec<String>,
    /// A replay file whose game the session resumes, saving nothing (`Live::resuming`).
    pub resume: Option<PathBuf>,
    /// A fresh game that an agent plays for the viewer (`Live::played_by`).
    pub played_by: Option<PlayedBy>,
    /// Measure the machine's search speed once the start screen shows (`Live::calibrating`).
    pub calibration: Option<Calibration>,
    /// Play multiplayer games only through a relay (`Settings::always_relay`).
    pub always_relay: bool,
}

/// A game that the agent `agent` plays for the viewer against `opponent`, with the deck `deck`
/// (a key in `vellum_protocol::DECKS`) dealt from `seed`.
#[derive(Clone)]
pub struct PlayedBy {
    pub agent: String,
    pub opponent: String,
    pub deck: String,
    pub seed: u64,
}

/// The saved settings that may already hold this machine's calibration, and the telemetry that
/// reports a new one.
#[derive(Clone, Default)]
pub struct Calibration {
    pub settings: Option<Settings>,
    pub telemetry: Option<Weak<Telemetry>>,
}

impl Setup {
    /// The `Live` this setup describes, sending its views to `inbox`, connected to multiplayer
    /// over iroh. Hosting and joining cost nothing until the player uses them, so every app is
    /// connected.
    ///
    /// # Panics
    ///
    /// When `played_by` names a deck that is not a key in `vellum_protocol::DECKS`. Each caller
    /// validates the deck before it builds a setup.
    #[must_use]
    pub fn build(&self, inbox: Inbox) -> Live {
        self.build_connected(inbox, |live, data| {
            connect_iroh(live, data, self.always_relay)
        })
    }

    /// As `build`, with `connect` in place of `connect_iroh`, so that a test can connect the
    /// session over `MemoryLink`. `connect` is given the data folder, if any.
    ///
    /// # Panics
    ///
    /// As `build`.
    #[must_use]
    pub fn build_connected(
        &self,
        inbox: Inbox,
        connect: impl FnOnce(Live, Option<PathBuf>) -> Live,
    ) -> Live {
        let mut live = Live::new(self.data.clone(), inbox)
            .offering(&self.offered)
            .uploading(self.replays.clone())
            .with_recovery_mode(self.recovery);
        live.modes = self.modes;
        if let Some(path) = &self.resume {
            live = live.resuming(path.clone());
        }
        live = connect(live, self.data.as_ref().map(|dirs| dirs.data.clone()));
        if let Some(game) = &self.played_by {
            // An agent's game measures nothing: it would compete with the agent's own search.
            return live
                .played_by(&game.agent, &game.opponent, &game.deck, game.seed)
                .expect("validated deck");
        }
        match &self.calibration {
            Some(calibration) if !self.recovery => live.calibrating(
                calibration.settings.as_ref(),
                calibration.telemetry.clone(),
                Box::new(|| Some(crate::calibration::measure())),
            ),
            _ => live,
        }
    }
}
