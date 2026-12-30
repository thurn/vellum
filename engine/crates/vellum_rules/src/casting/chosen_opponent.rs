//! An activated ability whose generic mana reads an opponent chosen as it is announced
//! ([`Players::ChosenForCost`](vellum_card::Players::ChosenForCost)): "X is the number of cards in an
//! opponent's hand."
//!
//! Implements: none. Announces a value of the rules that `casting` declares (see CR 601.2b).
//!
//! The opponent is chosen before anything else about the ability, since the total cost needs the
//! number (see CR 601.2f). It is no target (see CR 115.10a), so hexproof does not matter. The machine
//! asks for the player ([`CastStep::Reduced`]), and the ability's stack entry keeps the number that
//! the amounts come to as its X, so a hand that changes later changes nothing. With one opponent
//! nothing is asked, and an opponent for whom the player can't pay is not offered.
//!
//! [`CastStep::Reduced`]: crate::state::CastStep::Reduced

use crate::card::{Ability, Prompt, Purpose};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::amount_for_chosen;
use crate::layout::{Layout, Queue as _};
use crate::state::{CastStep, Casting, StackEntry, StackItem, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::chosen::ChosenValue;

use super::costs::{Payability, lock_reduction, total_cost};
use super::phyrexian;
use super::steps::{settle_optional_payment, top};

/// Whether `ability` has such a cost. One test in a game whose abilities cost no mana for an amount.
#[inline]
pub(super) fn is_named_by(t: &GameTable, ability: &Ability) -> bool {
    t.can(Capability::GivesCardAbilities) && ability.cost().names_chosen_opponent()
}

/// Whether `entry` is an ability with such a cost.
#[inline]
pub(super) fn of_entry<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    matches!(entry.item, StackItem::Activated { .. })
        && (entry.ability_in(t)).is_some_and(|ability| is_named_by(t, ability))
}

/// The generic mana that the amounts of `ability`, of the object in `slot`, come to for `player`
/// with `opponent` chosen. More than 255, the most mana a cost asks for, is 255.
#[cold]
#[inline(never)]
pub(super) fn amount<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
    opponent: Seat,
) -> u8 {
    ability
        .cost()
        .generic_amounts()
        .fold(0, |sum: u8, &amount| {
            let chosen = Some(ChosenValue::Player(opponent));
            let n = amount_for_chosen(s, t, slot, player, amount, chosen).unwrap_or(u32::MAX);
            sum.saturating_add(u8::try_from(n).unwrap_or(u8::MAX))
        })
}

/// The least that [`amount`] can be: whether the ability can be activated is asked about the opponent
/// for whom it costs the least. `None` with no opponent to choose.
#[cold]
#[inline(never)]
pub(super) fn least<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
) -> Option<u8> {
    (s.opponents_of(player).in_seat_order())
        .map(|opponent| amount(s, t, player, slot, ability, opponent))
        .min()
}

/// Settles the number of the ability on top of the stack with nothing asked, where its controller has
/// one opponent. Returns whether it did.
#[cold]
#[inline(never)]
pub(super) fn settled_alone<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
) -> bool {
    let Some(only) = s.opponents_of(player).sole() else {
        return false;
    };
    let n = amount(s, t, player, slot, ability, only);
    s.announce_x(L::Count::from(n));
    true
}

/// The question of which opponent to choose, of those for whom the player can pay.
#[cold]
#[inline(never)]
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    let ability = entry.ability_in(t).expect("an ability's entry");
    let source = entry.source().expect("an activated ability's source");
    // As a cost is found while X is announced: with the reductions of this cost.
    let trying = Casting {
        step: CastStep::X,
        ..*c
    };
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for opponent in s.players_in_turn_order(s.opponents_of(c.player)) {
        let mut entry = entry.clone();
        entry.x = L::Count::from(amount(s, t, c.player, source.slot, ability, opponent));
        let cost = total_cost(s, t, &entry, &trying)?;
        if Payability::of(s, t, &entry).covers(s, t, &trying, &entry, cost)? {
            list.push(Opt::Player(opponent))?;
        }
    }
    Ok(Decision::options(
        c.player,
        DecisionKind::ChooseObject,
        list,
        Prompt::new(Purpose::ChoosePlayer),
    ))
}

/// Keeps the number for the opponent answered on the ability's stack entry, and goes on with the rest
/// of what is announced.
#[cold]
#[inline(never)]
pub(super) fn choose<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    option: Option<Opt<L>>,
) -> Result<(), Full> {
    let Some(Opt::Player(opponent)) = option else {
        unreachable!("an opponent for the cost");
    };
    let entry = top(s);
    let ability = entry.ability_in(t).expect("an ability's entry");
    let source = entry.source().expect("an activated ability's source");
    let n = amount(s, t, c.player, source.slot, ability, opponent);
    s.announce_x(L::Count::from(n));
    c.step = phyrexian::after_x(s, t, top(s), c.free());
    // The mana is known only now, so what reduces it is found again (see CR 601.2f).
    lock_reduction(s, t, c)?;
    settle_optional_payment(s, t, c)
}
