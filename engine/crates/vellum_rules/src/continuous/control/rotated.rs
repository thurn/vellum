//! "Each player gains control of all nonland permanents other than [this] controlled by the next
//! player in the chosen direction", and "each player gains control of a nonland permanent of your
//! choice controlled by the player to their right."
//!
//! Implements: none. The parent module gives the control.

use vellum_card::{Filter, Objects, Players, Prompt, Purpose, Types, Zone};

use super::{control_changes, give_control};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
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
    give_all(run, taken)
}

/// [`ChoiceEffect::EachTakesFromRight`](vellum_card::ChoiceEffect::EachTakesFromRight): the
/// ability's controller chooses, for each player in turn order, one permanent passing `filter`
/// that the player seated to their right controls (see CR 608.2d: "the player announces these
/// while applying the effect"). Every choice is made before any control changes, then the
/// permanents change hands together, for the rest of the game (see CR 611.2a). A player with
/// nothing to their right gains nothing (see CR 609.3: "it does only as much as possible").
#[cold]
#[inline(never)]
pub(crate) fn each_takes_from_right<L: Layout>(
    run: &mut Run<'_, '_, L>,
    filter: Filter,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let permanents = run.state().permanents().slots();
    let candidates = run.scene().passing(permanents, filter);
    let you = run.you();
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let mut taken: Vec<(Permanent<L>, Seat)> = Vec::new();
    for taker in run.in_turn_order(Players::EachPlayer) {
        let Some(right) = run.state().seated_beside(taker, false) else {
            continue;
        };
        let theirs = candidates.filter(|slot| run.state().controller(slot) == right);
        if theirs.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        let picked = resolution.described_by(filter, |resolution| {
            choices::pick(game, resolution, you, theirs, prompt)
        })?;
        if let Some(permanent) = run.state().permanent_at(picked) {
            taken.push((permanent, taker));
        }
    }
    Ok(give_all(run, taken)?)
}

/// Gives each permanent to its new controller, all as one change of control.
fn give_all<L: Layout>(
    run: &mut Run<'_, '_, L>,
    taken: Vec<(Permanent<L>, Seat)>,
) -> Result<Outcome<L>, Full> {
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
