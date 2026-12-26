//! A scenario played for ante.

use vellum_engine::{GameTable, Zone};
use vellum_scenario_types::{PlayerSetup, Setup};

/// Makes `table` one for ante when `setup` says that its game is, or when one of its cards may be
/// played in no other game ([`GameTable::needs_ante`]), so that a scenario of such a card says
/// nothing of it.
pub(super) fn play_for(table: &mut GameTable, setup: &Setup) {
    if setup.plays_for_ante() || table.needs_ante() {
        table.play_for_ante();
    }
}

/// The cards that `player` starts with in exile and in the ante zone, each with its zone.
pub(super) fn exiled_and_anted(
    player: &PlayerSetup,
) -> impl Iterator<Item = (&'static str, Zone)> + '_ {
    let exiled = player.exile.iter().map(|&name| (name, Zone::Exile));
    exiled.chain(player.ante.iter().map(|&name| (name, Zone::Ante)))
}
