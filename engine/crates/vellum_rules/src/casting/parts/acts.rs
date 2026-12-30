//! What a player is said to have done by paying a part of a cost: waterbent, foraged, or activated
//! an ability by sacrificing permanents.
//!
//! Implements: none. Raises the acts that paying a cost performs (CR 118.1).

use super::{Casting, DELVE_PART, Full, GameTable, Layout, Paid, State, part_at, part_paid, top};
use vellum_card::Measure;
use vellum_kernel::Number as _;

use crate::card::{Act, Cost, CostAction, CostPart};
use crate::ids::Seat;
use crate::replacement::event::EventKind;
use crate::state::StackItem;
use crate::table::Capability;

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
        .map_while(|index| part_paid(s, t, entry, c, index))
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
    let by_way = (entry.costs().added_way())
        .and_then(|way| t.keyed_grants().added_at(way))
        .is_some_and(|(grant, _)| grant.is_forage());
    let forages = (0..DELVE_PART)
        .map_while(|index| part_at(s, t, entry, index).zip(part_paid(s, t, entry, c, index)))
        .any(|(listed, paid)| {
            (listed.is_forage() || by_way)
                && matches!(paid, Paid::Part(part) if halves.contains(part))
        });
    if forages {
        raise_foraged(s, t, c.player)?;
    }
    Ok(())
}

/// The ability on top of the stack has just been activated as the casting `c`: if its cost sacrificed
/// one or more permanents, its player activated it by a sacrifice ([`Act::ActivatesBySacrifice`]),
/// once however many they were. Only the parts of the ability's own cost are asked, so a permanent
/// sacrificed for a mana ability that paid for it is none (see [CR 605.3b]): "An activated mana
/// ability doesn't go on the stack". A part that may take nothing leaves the number it took as X
/// where the ability's effect reads that number ([`super::keeps_paid`]), as each printed does.
///
/// [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b
#[cold]
#[inline(never)]
pub(in crate::casting) fn sacrificed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<(), Full> {
    let entry = top(s);
    if !t.can(Capability::WatchesActivations) || !matches!(entry.item, StackItem::Activated { .. })
    {
        return Ok(());
    }
    let sacrifices = (0..DELVE_PART)
        .map_while(|index| part_paid(s, t, entry, c, index))
        .any(|paid| match paid {
            Paid::Part(
                CostPart::This(CostAction::Sacrifice) | CostPart::Granter(CostAction::Sacrifice),
            ) => true,
            Paid::Part(CostPart::Chosen(CostAction::Sacrifice, chosen)) => {
                !matches!(
                    chosen.measure,
                    Measure::ExactlyX | Measure::AtLeast(0) | Measure::UpTo(_)
                ) || !entry.x.is_zero()
            }
            Paid::Part(_) | Paid::Mana => false,
        });
    let source = entry.source();
    if sacrifices {
        let act = Act::ActivatesBySacrifice;
        crate::stack::trigger::player_acted_on(s, t, c.player, act, source)?;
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
