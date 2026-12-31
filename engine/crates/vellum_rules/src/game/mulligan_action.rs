//! Actions a player may take any time they could mulligan (see [CR 103.5b]).
//!
//! Implements: none. A part of the mulligans, whose module is [`super::start`].
//!
//! [CR 103.5b]: https://yawgatog.com/resources/magic-rules/#R1035b

use crate::bitboard::Bitboard;
use crate::card::Ability;
use crate::fixed::Full;
use crate::game::opening_hand;
use crate::ids::Seat;
use crate::interpret;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{MulliganStatus, State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};

/// The cards in `player`'s hand whose ability they may use rather than declare whether they take a
/// mulligan ([`Ability::any_time_you_could_mulligan`]). One test in a game with no such card.
pub(crate) fn cards<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    if !t.can(Capability::ActsInsteadOfMulligan) {
        return Bitboard::EMPTY;
    }
    s.zone(ZoneKey::Of(player, Zone::Hand))
        .filter(|slot| opening_hand::ability_where(s, t, slot, is_mulligan_action).is_some())
}

/// The cards `player` may put on the bottom for the mulligans they took. A player who is to act once
/// they have ([`MulliganStatus::WillAct`]) keeps the last card they could act with.
pub(crate) fn bottomable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    let hand = s.zone(ZoneKey::Of(player, Zone::Hand));
    if s.player(player).mulligan() != MulliganStatus::WillAct {
        return hand;
    }
    let acting = cards(s, t, player);
    if s.unstacked(acting).several() {
        hand
    } else {
        hand & !acting
    }
}

fn is_mulligan_action(ability: &Ability) -> bool {
    ability.mulligan_action().is_some()
}

/// Carries out the action `player` chose, with a card of their hand that has one, and has them
/// declare again (see [CR 103.5b]): "If the player performs the action, they then declare whether they
/// will take a mulligan." Every such card in the hand does the same, so which of them acts is not
/// remembered. The cards they owe for the mulligans they took are on the bottom by now
/// ([`bottomable`]).
///
/// [CR 103.5b]: https://yawgatog.com/resources/magic-rules/#R1035b
#[cold]
#[inline(never)]
pub(crate) fn act<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
) -> Result<(), Full> {
    s.declare_again(player);
    let Some(slot) = cards(s, t, player).min(|slot| slot) else {
        return Ok(());
    };
    let Some((index, ability)) = opening_hand::ability_where(s, t, slot, is_mulligan_action) else {
        return Ok(());
    };
    let activation = opening_hand::activation(s, t, player, slot, index);
    interpret::opening_hand_action(s, t, sink, &activation, ability)
}
