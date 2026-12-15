//! What the zone-change pipeline notes as a permanent leaves the battlefield or a card goes to a
//! graveyard, for the cards that ask about it later in the turn.
//!
//! Implements: none. Revolt is an ability word, and [`super`] runs the zone change itself.

use vellum_card::{Span, Types};

use super::PreparedMove;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{Count, State, TurnFlag, Zone};
use crate::table::GameTable;
use vellum_kernel::PlayerSet;

/// Notes of each permanent of the batch that leaves the battlefield that a permanent its
/// controller controlled left this turn (see CR 603.6c: "Leaves-the-battlefield abilities
/// trigger when a permanent moves from the battlefield to another zone"). Phasing out moves
/// nothing (see CR 702.26d), so it never comes here.
#[cold]
#[inline(never)]
pub(super) fn note_left_battlefield<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
) {
    let left = PlayerSet::of(
        moves
            .iter()
            .filter(|&&(_, from, dest, _, _)| {
                from == Zone::Battlefield && dest != Zone::Battlefield
            })
            .map(|&(slot, ..)| s.controller(slot)),
    );
    for controller in left.in_seat_order() {
        s.flag_turn(t, TurnFlag::LeftBattlefield, controller);
    }
}

/// Whether a card of the game reads the creatures that died or the times a player descended
/// this turn: two loads of the table.
#[inline]
pub(super) fn counts_graveyard(t: &GameTable) -> bool {
    t.tally_place(Count::CreaturesDied, Span::ThisTurn)
        .is_some()
        || t.tally_place(Count::Descended, Span::ThisTurn).is_some()
}

/// Counts what the batch puts into graveyards, before the move ends what each object was: each
/// creature that dies for its controller, by last known information (see [CR 700.4]): "The
/// term dies means 'is put into a graveyard from the battlefield.'", tokens included; and each
/// permanent card for its owner, from any zone (see [CR 700.11]): "'The number of times [a
/// player] descended this turn' means 'the number of permanent cards put into [that player's]
/// graveyard from anywhere this turn.'" A token or a copy of a spell is no card. A card has
/// its front face's characteristics in a graveyard, so that face says whether it is a
/// permanent card.
///
/// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
/// [CR 700.11]: https://yawgatog.com/resources/magic-rules/#R70011
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a graveyard has the characteristics of its front face"
)]
pub(super) fn note_put_into_graveyards<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
) -> Result<(), Full> {
    for &(slot, from, dest, _, _) in moves {
        if dest != Zone::Graveyard {
            continue;
        }
        if from == Zone::Battlefield && s.types(t, slot).intersects(Types::CREATURE) {
            let controller = s.controller(slot);
            s.count(t, Count::CreaturesDied, controller)?;
        }
        let object = s.object(slot);
        let card =
            (s.card_def(t, slot)).filter(|_| !object.is_token() && !L::TOKEN_POOL.contains(slot));
        if let Some(owner) = object.owner()
            && card.is_some_and(|def| def.front().types.intersects(Types::PERMANENT))
        {
            s.count(t, Count::Descended, owner)?;
        }
    }
    Ok(())
}
