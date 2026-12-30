//! "Each player gains control of all nonland permanents other than [this] controlled by the next
//! player in the chosen direction."
//!
//! Implements: none. The parent module gives the control.

use vellum_card::{Filter, Objects, Types, Zone};

use super::{control_changes, give_control};
use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::state::Duration;
use vellum_kernel::reference::Permanent;

/// All nonland permanents but the one the ability is on: another permanent of the same name moves.
const OTHER_NONLANDS: Objects = Objects::Other(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::Not(&Filter::Types(Types::LAND)),
});

/// [`ChoiceEffect::RotateNonlands`](vellum_card::ChoiceEffect::RotateNonlands): each player takes
/// what the player beside them controls, on their left if `left`. So each permanent goes to the
/// player on the other side of its controller. Who takes what is settled before anything moves, and
/// then all of it changes hands together, for the rest of the game (see CR 611.2a). With one player
/// left nothing moves. The outcome is the permanents that changed control.
#[cold]
#[inline(never)]
pub(crate) fn rotate_nonlands<L: Layout>(
    run: &mut Run<'_, '_, L>,
    left: bool,
) -> Result<Outcome<L>, Full> {
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let slots = run.permanents(OTHER_NONLANDS).slots();
    let game = run.game();
    let order = game.state.in_game_order(game.table, slots)?;
    let taken: Vec<(Permanent<L>, Seat)> = (order.iter())
        .filter_map(|&slot| {
            let taker = game
                .state
                .seated_beside(game.state.controller(slot), !left)?;
            Some((game.state.permanent_at(slot)?, taker))
        })
        .collect();
    let mut moved = Bitboard::EMPTY;
    for (permanent, taker) in taken {
        let (game, resolution) = run.resolving();
        let lasting = (Duration::Indefinite, None);
        give_control(game, resolution, permanent, taker, lasting)?;
        moved.insert(permanent.slot());
    }
    control_changes::changed(run.game())?;
    Ok(Outcome::acted_on(run.state(), moved))
}
