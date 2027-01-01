//! The rule changes about equip abilities ([`Governed::Equip`]): when a player may activate them,
//! and that the first one of a turn costs {0}.
//!
//! Implements: none. It reads the rule changes in force for the activation steps.
//!
//! [`Governed::Equip`]: vellum_card::Governed::Equip

use vellum_card::{CostPart, EquipRule, Governed, Limit, Span};
use vellum_kernel::trackers::Count;

use crate::card::Ability;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Whether a rule change in force lets `player` activate `ability` any time they could cast an
/// instant, though it says "Activate only as a sorcery" (see CR 702.6a), as "You may activate equip
/// abilities any time you could cast an instant." does. One test in a game with no such card.
#[inline]
pub(crate) fn equips_as_instant<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    ability: &Ability,
) -> bool {
    in_force(s, t, player, RuleKind::EquipAsInstant) && ability.is_equip()
}

/// Whether `player` pays {0} rather than the cost of `ability`: the first equip ability they
/// activate during their own turn, under "You may pay {0} rather than pay the equip cost of the
/// first equip ability you activate during each of your turns.", or during any turn under "each
/// turn" ([`EquipRule::FirstEachTurnIsFree`]). An alternative cost replaces the
/// whole cost, and what raises the total is added to it (see CR 118.9d). One test in a game with no
/// such card.
#[inline]
pub(crate) fn first_equip_is_free<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    ability: &Ability,
) -> bool {
    free_equip(s, t, player, ability, 0)
}

/// [`first_equip_is_free`] once `begun` equip abilities have been counted this turn before
/// `ability`, or with it where it is already on the stack.
#[inline]
fn free_equip<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    ability: &Ability,
    begun: u8,
) -> bool {
    in_force(s, t, player, RuleKind::FirstEquipIsFree)
        && ability.is_equip()
        && (s.turn().active() == player || free_each_turn(s, t, player))
        && s.counted(t, Count::EquipActivations, Span::ThisTurn, player) == L::Count::from(begun)
}

/// Whether the equip ability on top of the stack, which [`equip_begun`] has counted, may be
/// paid for with {0} and `player` is asked whether to (see CR 118.9).
pub(crate) fn may_decline_free_equip<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    ability: &Ability,
) -> bool {
    free_equip(s, t, player, ability, 1) && may_prefer_equip_cost(s, t, player, ability)
}

/// Whether `player`, offered {0} rather than the equip cost of `ability`, could want to pay that
/// cost: it has a part other than mana, or it has mana and an ability waits to see how much mana
/// they spend activating one. The choice of X decides it for a cost with {X}.
#[cold]
#[inline(never)]
pub(crate) fn may_prefer_equip_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    ability: &Ability,
) -> bool {
    let cost = ability.cost();
    ability.is_equip()
        && !cost.announces_x()
        && (beyond_mana(cost.parts())
            || (!cost.mana.is_zero() || !cost.parts().is_empty())
                && crate::stack::trigger::watches_activation_mana(s, t, player))
}

/// Whether any of `parts`, or of an alternative among them, is paid with something but mana.
fn beyond_mana(parts: &[CostPart]) -> bool {
    parts.iter().any(|part| match part {
        CostPart::GenericMana(_)
        | CostPart::GenericFor(_)
        | CostPart::ManaForEach(..)
        | CostPart::ManaForOthersInGraveyard(_)
        | CostPart::ItsManaCost
        | CostPart::ManaCostOf(_) => false,
        CostPart::OneOf(alternatives) => alternatives.iter().any(|a| beyond_mana(a.parts())),
        CostPart::SpendOnlyOnX(_)
        | CostPart::SpendOnlyOnXColors(_)
        | CostPart::This(_)
        | CostPart::Chosen(..)
        | CostPart::Loyalty(_)
        | CostPart::Life(_)
        | CostPart::LifeFor(_)
        | CostPart::LifeX
        | CostPart::OpponentGainsLife(_)
        | CostPart::EachOtherPlayerGainsLife(_)
        | CostPart::TargetOpponentDraws(_)
        | CostPart::DiscardHand
        | CostPart::RevealHand
        | CostPart::GetPoison(_)
        | CostPart::StickerKicker
        | CostPart::PayCounters(..)
        | CostPart::PayCountersFor(..)
        | CostPart::PayCountersX(_)
        | CostPart::Mill(_)
        | CostPart::ExileTop(_)
        | CostPart::ExileTopOfGraveyard { .. }
        | CostPart::Materials(_)
        | CostPart::DiscardAtRandom(_)
        | CostPart::DiscardAtRandomX
        | CostPart::RollDie(_)
        | CostPart::Granter(_)
        | CostPart::UnattachFromSource(_)
        | CostPart::PaidCardManaCost
        | CostPart::Choose(_)
        | CostPart::Behold(_)
        | CostPart::BeholdAndExile(_)
        | CostPart::BeholdMany { .. }
        | CostPart::LoyaltyX => true,
    })
}

/// Whether a rule in force makes `player`'s first equip ability of each turn free, another
/// player's turns included.
#[cold]
fn free_each_turn<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    let rules = t.rules_of(RuleKind::FirstEquipIsFree);
    (s.rules_for(player).common(rules).iter()).any(|id| {
        matches!(
            t.rule(id).what,
            Governed::Equip(EquipRule::FirstEachTurnIsFree)
        )
    })
}

/// Whether `player` pays {0} rather than the cost of `ability` of the object in `source`: a
/// first equip ability ([`first_equip_is_free`]), or a cycling ability or a first power-up ability
/// that a permanent offers for {0} (see CR 118.9). Two tests of the table in a game with no such
/// card.
#[inline]
pub(crate) fn pays_nothing<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
) -> bool {
    first_equip_is_free(s, t, player, ability)
        || (!t.rules_of(RuleKind::AbilityCost).is_empty()
            && offered_for_nothing(s, t, player, source, ability))
}

/// Whether a permanent offers `ability` for {0}, in a game with a card that changes what some
/// abilities cost.
#[cold]
#[inline(never)]
fn offered_for_nothing<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
) -> bool {
    (ability.is_cycling()
        || (ability.limit() == Limit::PowerUp && super::power_up::asks_for_first(t)))
        && crate::continuous::ability_cost::reductions(s, t, player, source, ability).free
}

#[inline]
fn in_force<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, kind: RuleKind) -> bool {
    let rules = t.rules_of(kind);
    !rules.is_empty() && !s.rules_for(player).common(rules).is_empty()
}

/// Counts `ability` if it is an equip ability that `player` begins to activate, in a game a card
/// of which asks which one was the first of the turn.
#[inline]
pub(crate) fn equip_begun<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    ability: &Ability,
) -> Result<(), Full> {
    if t.rules_of(RuleKind::FirstEquipIsFree).is_empty() || !ability.is_equip() {
        return Ok(());
    }
    s.count(t, Count::EquipActivations, player)?;
    // A static ability may read a count of the turn, and announcing the ability goes on.
    crate::continuous::layers::rederive(s, t)
}
