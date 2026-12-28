//! The triggered ability of rad counters ([CR 729.1]): "There is an inherent triggered ability
//! associated with rad counters. This ability has no source and is controlled by the active
//! player." Its text is a definition of the card vocabulary
//! ([`vellum_card::designations::RADIATION`]), which a table holds when a card of its game gives
//! rad counters. This module says when it is matched ([`watching`]) and which loss of life is
//! its own ([`cause_of`]).
//!
//! Implements: CR 122.1i, CR 729
//!
//! [CR 729.1]: https://yawgatog.com/resources/magic-rules/#R7291

use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// What had a player lose life, for an effect that replaces only the life lost "from radiation"
/// ([CR 729.1a]): "A card that refers to life loss “from radiation” refers to life lost as a
/// result of the triggered ability associated with rad counters." Why a player lost the game is
/// another question ([`crate::replacement::event::LossCause`]).
///
/// [CR 729.1a]: https://yawgatog.com/resources/magic-rules/#R7291a
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LifeLossCause {
    /// Any other effect, damage or payment.
    Ordinary,
    /// The triggered ability of rad counters.
    Radiation,
}

/// The active player and the definition of the ability of rad counters, in a game that has it,
/// for the beginning of a step or phase ([CR 122.1i]): "One or more rad counters on a player
/// cause a triggered ability to trigger at the beginning of that player’s precombat main phase."
/// Its own condition asks for the counters.
///
/// [CR 122.1i]: https://yawgatog.com/resources/magic-rules/#R1221i
pub(crate) fn watching<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    k: EventKind,
) -> Option<(Seat, L::Card)> {
    if k != EventKind::Step || !t.can(Capability::Radiation) {
        return None;
    }
    Some((s.turn().active(), t.radiation_card()?))
}

/// What has a player lose life as `run` carries out an instruction: the ability of rad counters,
/// or a copy of it, or anything else.
pub(crate) fn cause_of<L: Layout>(run: &Run<'_, '_, L>, t: &GameTable) -> LifeLossCause {
    if t.can(Capability::Radiation) && t.radiation_card() == Some(run.ability_card()) {
        LifeLossCause::Radiation
    } else {
        LifeLossCause::Ordinary
    }
}
