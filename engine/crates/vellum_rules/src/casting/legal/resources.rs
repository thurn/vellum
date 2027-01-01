//! Whether a player has what the parts of an activated ability's cost take, mana aside: the
//! objects, the life, the counters and the cards of their library (see [CR 118.3]): "A player
//! can't pay a cost without having the necessary resources to pay it fully."
//!
//! Implements: none. Reads the costs `casting::parts` pays.
//!
//! [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183

use crate::card::{Ability, Amount, CostAction, CostPart, Players, Words};
use crate::fixed::Full;
use crate::game::life;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;
use vellum_kernel::reference::Hand;

use super::super::parts;
use super::super::x_options::counters_cover_x;
use super::Situation;

/// Whether `player` has the objects to pay every part of the cost of the ability `a` of the object
/// in `slot` that is paid with objects, and for a crew or saddle ability enough creatures that can
/// crew or saddle ([`parts::has_crew`]).
pub(super) fn ability_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    a: &Ability,
    words: Words,
) -> bool {
    let parts = a.cost().parts();
    let payable = parts.iter().all(|part| match part {
        CostPart::Chosen(action, chosen) if *action != CostAction::Untap => {
            let chosen = parts::beside_source(*action, chosen, parts);
            parts::payable_through(s, t, player, slot, *action, &chosen, words)
        }
        CostPart::Materials(chosen) => parts::materials_payable(s, t, player, slot, chosen, words),
        CostPart::Behold(_) | CostPart::BeholdAndExile(_) | CostPart::BeholdMany { .. } => {
            parts::behold_payable(s, t, player, slot, part, words)
        }
        CostPart::This(CostAction::PutCounters(kind, _)) => {
            !crate::continuous::rule_change::permanent_cant_get_counters(s, t, slot, *kind)
        }
        // Its mana abilities may tap the permanents an untap part untaps, so that is asked with
        // the mana ([`super::activation`]).
        CostPart::Chosen(..)
        | CostPart::This(_)
        | CostPart::Loyalty(_)
        | CostPart::LoyaltyX
        | CostPart::Life(_)
        | CostPart::LifeFor(_)
        | CostPart::LifeX
        | CostPart::GenericFor(_)
        | CostPart::ManaForEach(..)
        | CostPart::ManaForOthersInGraveyard(_)
        | CostPart::PayCounters(..)
        | CostPart::PayCountersX(_)
        | CostPart::PayCountersFor(..)
        | CostPart::OneOf(_)
        | CostPart::Mill(_)
        | CostPart::ExileTop(_)
        | CostPart::ExileTopOfGraveyard { .. }
        | CostPart::Choose(_)
        | CostPart::DiscardHand
        | CostPart::RevealHand
        | CostPart::GetPoison(_)
        | CostPart::StickerKicker
        | CostPart::DiscardAtRandom(_) | CostPart::DiscardAtRandomX | CostPart::RollDie(_)
        // `granter_payable` says whether it is there.
        | CostPart::SpendOnlyOnXColors(_)
        | CostPart::SpendOnlyOnX(_)
        | CostPart::ItsManaCost
        | CostPart::OpponentGainsLife(_)
        | CostPart::EachOtherPlayerGainsLife(_)
        | CostPart::TargetOpponentDraws(_)
        | CostPart::ManaCostOf(_)
        | CostPart::PaidCardManaCost
        | CostPart::GenericMana(_)
        | CostPart::Granter(_)
        | CostPart::UnattachFromSource(_) => true,
    });
    payable && parts::has_crew(s, t, player, slot, a, words)
}

/// The life that the ability `a` of the object in `slot` costs `player`, where its cost is life
/// equal to an amount ([`crate::card::Cost::life_for`]): "Equip—Pay 1 life for each card in your
/// hand." None for any other cost.
///
/// # Errors
///
/// `Full` if the amount can't be worked out in this layout.
#[inline]
pub(in crate::casting) fn life_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    a: &Ability,
) -> Result<Option<u32>, Full> {
    (a.cost().life_for())
        .map(|amount| crate::interpret::amount_for(s, t, slot, player, *amount))
        .transpose()
}

/// The life that the ability `a` of the object in `slot` costs `player` to activate now, where that
/// is life equal to an amount, and 0 for any other cost.
#[cold]
#[inline(never)]
pub fn life_cost_for_amount<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    a: &Ability,
) -> u32 {
    (life_for(s, t, player, slot, a).ok().flatten()).unwrap_or(0)
}

/// Whether `amount` counts the colors in the color identity of `player`'s commander and they have
/// none, so that a cost of that much life can't be paid (see [CR 903.4f]): "If an ability refers to
/// the colors or number of colors in a commander's color identity, that quality is undefined if
/// that player doesn't have a commander."
///
/// [CR 903.4f]: https://yawgatog.com/resources/magic-rules/#R9034f
fn undefined<L: Layout>(s: &State<L>, player: Seat, amount: &Amount) -> bool {
    matches!(amount, Amount::IdentityColors(Players::You)) && s.commanders_of(player).is_empty()
}

/// Whether `player` can pay every part of the printed cost of `a`, the ability of the object in
/// `slot` that is being activated with `x` as its X, its mana aside.
pub(in crate::casting) fn printed_cost_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    a: &Ability,
    words: Words,
    x: u64,
) -> bool {
    ability_payable(s, t, player, slot, a, words)
        && player_resources_payable(s, t, player, a.cost().parts(), a.least_x())
        // An amount of life is the X of the activation.
        && (a.cost().life_for().is_none()
            || i64::try_from(x)
                .ok()
                .and_then(<L::Life as vellum_kernel::Number>::try_from_i64)
                .is_some_and(|life| life::can_pay_total_to_cast(s, t, player, life)))
}

/// The least X that the ability `a` of the object in `slot` is activated for, or the life it costs
/// where that is an amount, which its steps keep as an X: none where the player can't pay that life.
#[inline]
pub(super) fn least_paid_x<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    a: &Ability,
    pays_nothing: bool,
) -> Option<u64> {
    let Some(amount) = a.cost().life_for().filter(|_| !pays_nothing) else {
        return Some(a.least_x().into());
    };
    if undefined(s, now.player, amount) {
        return None;
    }
    let Ok(life) = life_for(s, t, now.player, slot, a) else {
        now.probe.mark_incomplete();
        return None;
    };
    let life = life?;
    <L::Life as vellum_kernel::Number>::try_from_i64(life.into())
        .is_some_and(|life| life::can_pay_total_to_cast(s, t, now.player, life))
        .then_some(life.into())
}

/// Whether `player` can pay the parts that cost life or counters. [`life::can_pay_to_cast`]
/// checks payments of life (see [CR 119.4](https://yawgatog.com/resources/magic-rules/#R1194)): "If a
/// cost or effect allows a player to pay an amount of life greater than 0, the player may do
/// so only if their life total is greater than or equal to the amount of the payment."
pub(super) fn player_resources_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    parts: &[CostPart],
    least_x: u8,
) -> bool {
    parts.iter().all(|part| match part {
        CostPart::GenericFor(_) | CostPart::ManaForEach(..) | CostPart::PayCountersFor(..) => {
            unreachable!("the card table refuses a cost the engine cannot pay")
        }
        CostPart::Life(n) => life::can_pay_to_cast(s, t, player, *n),
        // The least X may be; the X offered then stops at the player's life.
        CostPart::LifeX => life::can_pay_to_cast(s, t, player, least_x),
        CostPart::PayCounters(kind, _) => {
            parts::counter_parts_fit(s, t, player, *kind, || parts.iter())
        }
        // As for life: the X offered then stops at the player's counters.
        CostPart::PayCountersX(kind) => {
            counters_cover_x(s, t, player, parts, *kind, least_x.into())
        }
        CostPart::ExileTopOfGraveyard { .. } => {
            // The kernel refuses an ability's part whose filter reads words.
            parts::graveyard_top::cards(s, t, player, None, part, &Words::NONE).is_some()
        }
        CostPart::Mill(n) | CostPart::ExileTop(n) => parts::can_mill(s, player, *n),
        CostPart::OpponentGainsLife(_) | CostPart::EachOtherPlayerGainsLife(_) => {
            parts::life_given_payable(s, t, player, part)
        }
        CostPart::DiscardAtRandom(n) => {
            s.unstacked(s.cards_in(player, Hand).slots()).count() >= u32::from(*n)
        }
        // [`least_paid_x`] says whether the player has the life for an amount. X of a random
        // discard may be 0. A player can always roll a die.
        CostPart::DiscardAtRandomX
        | CostPart::RollDie(_)
        | CostPart::LifeFor(_)
        | CostPart::This(_)
        | CostPart::Chosen(..)
        | CostPart::Loyalty(_)
        | CostPart::LoyaltyX
        | CostPart::OneOf(_)
        | CostPart::DiscardHand
        | CostPart::RevealHand
        | CostPart::GetPoison(_)
        | CostPart::StickerKicker
        | CostPart::Choose(_)
        | CostPart::Materials(_)
        | CostPart::Behold(_)
        | CostPart::BeholdAndExile(_)
        | CostPart::BeholdMany { .. }
        | CostPart::SpendOnlyOnXColors(_)
        | CostPart::SpendOnlyOnX(_)
        | CostPart::ItsManaCost
        | CostPart::ManaCostOf(_)
        | CostPart::PaidCardManaCost
        | CostPart::GenericMana(_)
        | CostPart::ManaForOthersInGraveyard(_)
        | CostPart::Granter(_)
        | CostPart::UnattachFromSource(_)
        | CostPart::TargetOpponentDraws(_) => true,
    })
}
