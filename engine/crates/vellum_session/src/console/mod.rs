//! Shared `Game`-scoped console command runners (`decision`, `choose`, `pass`, `delegate`,
//! `concede`, `undo`, `checkpoints`, `rewind`, and direct state surgery) and hidden-zone
//! object collection.
//!
//! Both the client's `ConsoleService` and the offline `vellum_cli console` command register
//! these runners against a [`ConsoleGameHost`] implementation.

mod complete;
mod game_commands;
mod inspect;
pub use inspect::{finish_reply, header_lines};
mod surgery;

pub use complete::{ViewOnlyContext, collect_hidden_objects};

use vellum_console::{Registry, Reply};

use crate::protocol::PlayerView;
use crate::{Game, ReplayFile, Rewind};

/// Host interface through which shared `Game` console commands access and mutate a session or
/// offline replay.
pub trait ConsoleGameHost {
    /// Whether a live game or offline save is currently available.
    fn has_game(&self) -> bool;

    /// Live hosts read the published snapshot. An offline game can capture one directly.
    fn snapshot(&mut self) -> Result<std::sync::Arc<crate::InspectSnapshot>, Reply> {
        self.read_game(|game| std::sync::Arc::new(game.inspect_snapshot_now()))
    }

    /// Returns the current [`PlayerView`], or a console error reply if none is available.
    fn current_view(&mut self) -> Result<PlayerView, Reply>;

    /// Runs a read-only closure against the current [`Game`].
    fn read_game<R: Send + 'static>(
        &mut self,
        f: impl FnOnce(&mut Game) -> R + Send + 'static,
    ) -> Result<R, Reply>;

    /// Runs a state-editing closure against the current [`Game`], publishing any returned view.
    fn edit_game<R: Send + 'static>(
        &mut self,
        f: impl FnOnce(&mut Game) -> (R, Option<PlayerView>) + Send + 'static,
    ) -> Result<R, Reply>;

    /// Submits candidate `index` (with display `label`) for the open decision.
    fn choose_index(&mut self, index: usize, label: &str) -> Reply;

    /// Delegates the open decision to the AI.
    fn delegate(&mut self) -> Reply;

    /// Concedes the current game.
    fn concede(&mut self) -> Reply;

    /// Undoes up to `count` human decisions.
    fn undo(&mut self, count: usize) -> Reply;

    /// Returns a snapshot of the current [`ReplayFile`] for listing checkpoints.
    fn checkpoints_replay(&mut self) -> Result<ReplayFile, Reply>;

    /// Rewinds the game or save according to `rewind`.
    fn rewind(&mut self, rewind: &Rewind) -> Reply;
}

/// Registers all shared `Game` and decision/rewind command runners on `registry`.
pub fn register_game_commands<C: ConsoleGameHost + 'static>(registry: &mut Registry<C>) {
    game_commands::register(registry);
    surgery::register(registry);
    inspect::register(registry);
}
