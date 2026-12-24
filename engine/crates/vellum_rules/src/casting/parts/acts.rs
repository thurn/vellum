//! What a player is said to have done by paying a part of a cost: waterbent or foraged.
//!
//! Implements: none. Raises the acts that paying a cost performs (CR 118.1).

use super::{Casting, DELVE_PART, Full, GameTable, Layout, Paid, State, part_at, part_paid, top};
use crate::card::{Act, Cost};
use crate::ids::Seat;
use crate::replacement::event::EventKind;

/// The spell or ability on top of the stack has just been paid for as the casting `c`: if a
/// waterbend cost was part of its total cost, its player waterbends (see CR 701.67c, which
/// [`super::waterbend`] implements), even if mana alone paid it. Its caller tests first that a card of
/// the game listens for acts.
#[cold]
#[inline(never)]
pub(in crate::casting) fn waterbent<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<(), Full> {
    let entry = top(s);
    let waterbends = (0..DELVE_PART)
        .map_while(|index| part_paid(t, entry, c, index))
        .any(|paid| matches!(paid, Paid::Part(part) if part.is_waterbend()));
    if waterbends {
        crate::stack::trigger::player_acted(s, t, c.player, Act::Waterbends)?;
    }
    Ok(())
}

/// The spell or ability on top of the stack has just been paid for as the casting `c`: if the
/// way of a forage cost that its player chose was to forage, they forage (see CR 701.61a),
/// and paying the other way such a cost offers, mana, is no foraging.
#[cold]
#[inline(never)]
pub(in crate::casting) fn foraged<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<(), Full> {
    let halves = [
        Cost::FORAGE_EXILE.parts()[0],
        Cost::FORAGE_SACRIFICE.parts()[0],
    ];
    let entry = top(s);
    // A cast that a rule change allows "by foraging" lists the half it is paid with.
    let by_way = entry.costs().graveyard_way().is_some()
        && t.keyed_grants()
            .graveyard()
            .is_some_and(vellum_card::GraveyardGrant::is_forage);
    let forages = (0..DELVE_PART)
        .map_while(|index| part_at(t, entry, index).zip(part_paid(t, entry, c, index)))
        .any(|(listed, paid)| {
            (listed.is_forage() || by_way)
                && matches!(paid, Paid::Part(part) if halves.contains(part))
        });
    if forages {
        raise_foraged(s, t, c.player)?;
    }
    Ok(())
}

/// `player` has just paid a forage cost, however they paid it: a cost of a spell or an ability,
/// of a mana ability, or one an effect offers (see CR 701.61a). Matches the act against the act
/// triggers of a game whose cards listen for acts.
pub(crate) fn raise_foraged<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<(), Full> {
    if t.listens_anywhere().hears(EventKind::Acted) {
        crate::stack::trigger::player_acted(s, t, player, Act::Forages)?;
    }
    Ok(())
}
