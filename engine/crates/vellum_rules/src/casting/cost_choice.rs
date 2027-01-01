//! A choice of costs ([`CostPart::OneOf`]): which of its alternatives a spell's additional cost
//! or an ability's cost is paid with, chosen once the spell or ability is announced and before
//! its total cost is determined.
//!
//! Implements: CR 701.68b
//!
//! The player announces it with the other costs they intend to pay (see [CR 601.2b]): "If the
//! spell has alternative or additional costs that will be paid as it's being cast such as
//! buyback or kicker costs (see rules 118.8 and 118.9), the player announces their intentions
//! to pay any or all of those costs (see rule 601.2f)." The chosen alternative's mana is then
//! part of the total cost (see [CR 601.2f]): "The total cost is the mana cost or alternative
//! cost (as determined in rule 601.2b), plus all additional costs and cost increases, and minus
//! all cost reductions."
//!
//! An alternative the player can't pay is not offered (see [CR 118.3]): "A player can't pay a
//! cost without having the necessary resources to pay it fully." For blight that is the rule
//! of [CR 701.68b]: "If a player is given the choice to blight but is unable to put N -1/-1
//! counters on a creature they control (usually because they control no creatures), they can't
//! choose to blight." Where only one alternative can be paid, it is chosen without asking.
//!
//! The choice is kept in the casting ([`Casting::cost_choice`]) while the cost is paid, and
//! each alternative has at most one part (the card table refuses others), which is paid as
//! the choice's own part would be. A game whose cards have no choice of costs never comes here
//! ([`Capability::CostChoices`]).
//!
//! [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
//! [CR 701.68b]: https://yawgatog.com/resources/magic-rules/#R70168b

use super::legal;
use crate::card::{
    Ability, Castings, Cost, CostAction, CostPart, Face, Limit, ManaCost, Prompt, Purpose, Words,
};
use crate::continuous::rule_change;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt, Refusal};
use crate::fixed::Full;
use crate::game::life;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{CastStep, Casting, Pending, RuleKind, StackEntry, StackItem, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::UnsignedNumber as _;

use super::costs::{Payability, total_cost};
use super::steps::top;

/// The alternatives of the first choice of costs among `parts`, or none.
pub(super) fn among(parts: &'static [CostPart]) -> &'static [Cost] {
    parts
        .iter()
        .map(CostPart::alternatives)
        .find(|alternatives| !alternatives.is_empty())
        .unwrap_or(&[])
}

/// The alternatives of the choice of costs of the spell or ability `entry`: a spell's in its
/// additional cost, an ability's in its cost. None for a cost without one.
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
pub(super) fn of_entry<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> &'static [Cost] {
    match entry.item {
        StackItem::Spell { card, face, .. } => among(t.def(card).face(face).additional_cost),
        StackItem::Activated { .. } | StackItem::Triggered { .. } => entry
            .ability_in(t)
            .map_or(&[], |ability| among(ability.cost().parts())),
    }
}

/// The alternatives of the choice of costs of the spell or ability being cast, on top of the
/// stack, as its [`Purpose::CostChoice`] question offers them by index; none without one.
pub fn cost_alternatives<L: Layout>(s: &State<L>, t: &GameTable) -> &'static [Cost] {
    s.stack().last().map_or(&[], |entry| of_entry(t, entry))
}

/// The alternative at `index` that the [`Purpose::CostChoice`] question about the spell or ability on
/// top of the stack offers: one of [`cost_alternatives`], or, of an ability that may be activated
/// for {0}, that and its printed cost. Beside the alternatives of a printed cost, {0} is the last.
pub fn cost_alternative<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    index: u8,
) -> Option<&'static Cost> {
    let entry = s.stack().last()?;
    let alternatives = of_entry(t, entry);
    if let Some(printed) = beside_nothing(s, t, entry) {
        if alternatives.is_empty() {
            return [&Cost::NONE, printed].get(usize::from(index)).copied();
        }
        if usize::from(index) == alternatives.len() {
            return Some(&Cost::NONE);
        }
    }
    alternatives.get(usize::from(index))
}

/// Whether the player says as they activate `ability` whether they pay {0} rather than its cost,
/// where a permanent offers that. Of a cycling or power-up ability
/// ([`vellum_card::CostedAbilities::free_costs`]) they say with X for a cost with {X}, and as a
/// choice of costs where they may prefer the printed one ([`may_be_preferred`]). Of an equip
/// ability ([`vellum_card::EquipRule::FirstIsFree`]) they say as a choice of costs where they may
/// prefer the printed one ([`rule_change::may_prefer_equip_cost`]).
pub(super) fn says_whether_free<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    ability: &Ability,
) -> bool {
    may_be_offered_free(ability)
        && (ability.cost().announces_x() || may_be_preferred(ability.cost()))
        || ability.is_equip() && rule_change::may_prefer_equip_cost(s, t, player, ability)
}

fn may_be_offered_free(ability: &Ability) -> bool {
    ability.is_cycling() || ability.limit() == Limit::PowerUp
}

/// The ability `entry` on the stack, if a permanent now lets its player pay {0} rather than its
/// cost and they say whether they do: a cycling or power-up ability
/// ([`vellum_card::CostedAbilities::free_costs`]), or an equip ability whose cost they may prefer.
/// One test in a game with no such card.
#[inline]
pub(super) fn offered_free<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> Option<&'static Ability> {
    if t.rules_of(RuleKind::AbilityCost).is_empty()
        && t.rules_of(RuleKind::FirstEquipIsFree).is_empty()
    {
        return None;
    }
    let StackItem::Activated { of, .. } = entry.item else {
        return None;
    };
    let ability = (entry.ability_in(t))
        .filter(|ability| may_be_offered_free(ability) || ability.is_equip())?;
    let source = of.source.filter(|&source| s.is_current(source))?;
    let player = entry.controller();
    let offered = if ability.is_equip() {
        rule_change::may_decline_free_equip(s, t, player, ability)
    } else {
        rule_change::pays_nothing(s, t, player, source.slot, ability)
    };
    offered.then_some(ability)
}

/// The printed cost of the ability `entry`, where its player may pay that or {0} and could
/// want either: "you may pay {0} rather than pay cycling costs" leaves "Cycling—Pay 2 life" and
/// "Cycling—Sacrifice a land" to be paid. No player prefers to pay mana, so a cycling or power-up
/// cost of mana alone is not asked about, and for one with {X} the choice of X decides it.
fn beside_nothing<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> Option<&'static Cost> {
    (offered_free(s, t, entry))
        .filter(|ability| ability.is_equip() || may_be_preferred(ability.cost()))
        .map(Ability::cost)
}

/// Whether a player offered {0} rather than the printed cost `cost` is asked which to pay
/// ([`beside_nothing`]).
pub(super) fn may_be_preferred(cost: &Cost) -> bool {
    let discards = |part: &CostPart| *part == CostPart::DISCARD;
    cost.mana.is_zero()
        && cost.parts().iter().any(|part| !discards(part))
        && (cost.parts().iter())
            .all(|part| discards(part) || matches!(part, CostPart::Life(_) | CostPart::Chosen(..)))
}

/// The part paid for `part` by the casting `c`: the chosen alternative's own part where `part`
/// is a choice of costs, or `None` where that alternative is mana alone, which the total
/// cost has; `part` itself otherwise.
#[inline]
pub(super) fn paid_part<L: Layout>(
    part: &'static CostPart,
    c: &Casting<L>,
) -> Option<&'static CostPart> {
    let CostPart::OneOf(alternatives) = part else {
        return Some(part);
    };
    let chosen = c
        .cost_choice()
        .expect("a choice of costs is chosen before it is paid");
    alternatives[usize::from(chosen)].parts().first()
}

/// `cost` with the mana of the alternative the casting `c` chose added, as an additional cost
/// is (see CR 601.2f), where the spell's face has a choice of costs.
#[cold]
#[inline(never)]
pub(super) fn with_spell_choice<L: Layout>(
    face: &Face,
    c: &Casting<L>,
    cost: ManaCost<u64>,
    x: u64,
) -> ManaCost<u64> {
    let alternatives = among(face.additional_cost);
    // A cost with one alternative, "waterbend {X}", is no choice. X is announced before the
    // step that chooses, and what the player can pay bounds it.
    let chosen = c
        .cost_choice()
        .or_else(|| (alternatives.len() == 1).then_some(0));
    match chosen {
        Some(chosen) => plus(cost, alternatives[usize::from(chosen)].mana, x),
        None => cost,
    }
}

/// The mana of the alternative the casting `c` chose, added to an ability's printed `cost`.
#[cold]
#[inline(never)]
pub(super) fn with_ability_choice<L: Layout>(
    cost: &Cost,
    c: &Casting<L>,
    printed: ManaCost,
) -> ManaCost {
    match c.cost_choice() {
        Some(chosen) => printed.plus(among(cost.parts())[usize::from(chosen)].mana),
        None => printed,
    }
}

/// `base` with `mana` added, its {X} as `x` generic mana: an alternative of
/// [`crate::card::CostPart::spell_waterbend`] may have {X}, as Crashing Wave's "waterbend {X}".
fn plus(base: ManaCost<u64>, mana: ManaCost, x: u64) -> ManaCost<u64> {
    let xs = u64::from(mana.x).saturating_mul(x);
    let mana = ManaCost { x: 0, ..mana };
    base.map_generic(|_| 0u8).plus(mana).map_generic(|generic| {
        base.generic
            .saturating_add(u64::from(generic))
            .saturating_add(xs)
    })
}

/// Whether `player` has what it takes to pay the parts of the alternative `cost`, of the
/// spell or ability of the object in `itself`, read through `words`. Its mana is asked
/// with the rest of the total cost.
pub(crate) fn parts_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    cost: &Cost,
    words: Words,
) -> bool {
    cost.parts().iter().all(|part| match part {
        CostPart::Chosen(action, chosen) => {
            // Of an ability, only crew offers a total-power alternative. Exclude creatures that
            // cannot crew before offering it (see CR 118.3: "A player can't pay a
            // cost without having the necessary resources to pay it fully.").
            if let crate::card::Measure::TotalPower(n) = chosen.measure {
                let able =
                    super::parts::candidates_through(s, t, player, itself, *action, chosen, words);
                let purpose = super::parts::power_purpose(s, itself);
                let able = able.filter(|slot| {
                    purpose != Purpose::Crew
                        || !crate::continuous::rule_change::cant_crew(s, t, slot)
                });
                return s
                    .each_token(able)
                    .sum(|slot| crate::continuous::rule_change::crew_power(s, t, slot, purpose))
                    >= u64::from(n);
            }
            let chosen = super::parts::beside_source(*action, chosen, cost.parts());
            super::parts::payable_through(s, t, player, itself, *action, &chosen, words)
        }
        CostPart::Behold(_) | CostPart::BeholdAndExile(_) | CostPart::BeholdMany { .. } => {
            super::parts::behold_payable(s, t, player, itself, part, words)
        }
        CostPart::OpponentGainsLife(_) | CostPart::EachOtherPlayerGainsLife(_) => {
            super::parts::life_given_payable(s, t, player, part)
        }
        CostPart::Life(n) => life::can_pay_to_cast(s, t, player, *n),
        CostPart::PayCounters(kind, _) => {
            super::parts::counter_parts_fit(s, t, player, *kind, || cost.parts().iter())
        }
        // See CR 118.3: "a permanent that's already tapped can't be tapped to pay a cost". See
        // CR 602.5a: "A creature's activated ability with the tap symbol ... in its activation
        // cost can't be activated unless the creature has been under its controller's control
        // since the start of their most recent turn."
        CostPart::This(CostAction::Tap) => s.permanent_at(itself).is_some_and(|_| {
            let o = s.object(itself);
            let d = s.derived(itself);
            let sick = crate::continuous::rule_change::too_new_to_tap(s, t, itself, d);
            !o.is_tapped()
                && !sick
                && !crate::continuous::rule_change::tap_abilities_banned(s, t, itself)
        }),
        CostPart::This(CostAction::RemoveCounter(kind)) => {
            crate::zones::counters::any::removable(s, t, itself, *kind) >= 1
        }
        CostPart::This(CostAction::RemoveCounters(kind, vellum_card::Removed::Exactly(n))) => {
            crate::zones::counters::any::removable(s, t, itself, *kind) >= u64::from(*n)
        }
        CostPart::This(CostAction::Sacrifice) => {
            !crate::continuous::rule_change::cant_sacrifice_to_pay(s, t, player, itself)
        }
        CostPart::This(CostAction::PutCounters(kind, _)) => {
            !crate::continuous::rule_change::permanent_cant_get_counters(s, t, itself, *kind)
        }
        CostPart::This(_) => true,
        CostPart::Loyalty(_)
        | CostPart::LoyaltyX
        | CostPart::LifeFor(_)
        | CostPart::LifeX
        | CostPart::GenericFor(_)
        | CostPart::ManaForEach(..)
        | CostPart::ManaForOthersInGraveyard(_)
        | CostPart::PayCountersFor(..)
        | CostPart::PayCountersX(_)
        | CostPart::OneOf(_)
        | CostPart::DiscardHand
        | CostPart::RevealHand
        | CostPart::GetPoison(_)
        | CostPart::StickerKicker
        | CostPart::Mill(_)
        | CostPart::ExileTop(_)
        | CostPart::ExileTopOfGraveyard { .. }
        | CostPart::Choose(_)
        | CostPart::Materials(_)
        | CostPart::DiscardAtRandom(_)
        | CostPart::DiscardAtRandomX
        | CostPart::RollDie(_)
        | CostPart::TargetOpponentDraws(_)
        | CostPart::SpendOnlyOnXColors(_)
        | CostPart::SpendOnlyOnX(_)
        | CostPart::ItsManaCost
        | CostPart::ManaCostOf(_)
        | CostPart::PaidCardManaCost
        | CostPart::GenericMana(_)
        | CostPart::Granter(_)
        | CostPart::UnattachFromSource(_) => {
            unreachable!("the card table refuses an alternative the engine cannot pay")
        }
    })
}

/// Whether `player` can pay the parts of the alternative `cost` of the spell or ability `entry` on
/// the stack: a spell's beside its other costs.
pub(super) fn entry_can_pay<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    entry: &StackEntry<L>,
    cost: &'static Cost,
) -> bool {
    let itself = entry
        .object()
        .expect("a spell's card or an ability's source")
        .slot;
    match spell_of(t, entry) {
        Some((face, costs)) => {
            super::parts::alternative_payable(s, t, player, itself, face, costs, cost)
        }
        None => parts_payable(s, t, player, itself, cost, s.entry_words(entry)),
    }
}

/// The face and the casting options of `entry`, if it is a spell.
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
fn spell_of<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> Option<(&'static Face, Castings)> {
    match entry.item {
        StackItem::Spell {
            card, face, costs, ..
        } => Some((t.def(card).face(face), costs)),
        StackItem::Activated { .. } | StackItem::Triggered { .. } => None,
    }
}

/// Whether `face` may have a choice of costs. One test in a game whose cards have none.
#[inline]
pub(super) fn may_choose(t: &GameTable, face: &Face) -> bool {
    t.can(Capability::CostChoices) && !face.additional_cost.is_empty()
}

/// Try the least expensive alternative first. Making its mana may consume a card or
/// permanent its other parts need. Each retry starts from `base` so that cost increases,
/// reductions and minimums apply to the full cost with that alternative (see CR 601.2f).
#[inline]
#[allow(clippy::too_many_arguments)]
pub(super) fn spell_refusal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    (face, costs): (&Face, Castings),
    base: ManaCost<u64>,
    x: u64,
    life: u8,
    check: &dyn Fn(ManaCost<u64>, Option<u8>) -> Option<Refusal<L>>,
) -> Option<Refusal<L>> {
    if !may_choose(t, face) {
        return check(base, None);
    }
    alternatives_refusal(s, t, player, slot, (face, costs), base, x, life, check)
}

#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn alternatives_refusal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    (face, costs): (&Face, Castings),
    base: ManaCost<u64>,
    x: u64,
    life: u8,
    check: &dyn Fn(ManaCost<u64>, Option<u8>) -> Option<Refusal<L>>,
) -> Option<Refusal<L>> {
    let alternatives = among(face.additional_cost);
    if alternatives.is_empty() {
        return check(base, None);
    }
    let spell = Some((face, costs));
    let Some(least) = least_alternative(s, t, player, slot, spell, alternatives, life) else {
        return Some(Refusal::Cost);
    };
    let try_choice = |index: u8| {
        let mana = alternatives[usize::from(index)].mana;
        check(plus(base, mana, x), Some(index))
    };
    let refusal = try_choice(least)?;
    if matches!(refusal, Refusal::Cost) {
        for (index, cost) in (0u8..).zip(alternatives) {
            if index != least && eligible(s, t, player, slot, spell, cost, life) {
                try_choice(index)?;
            }
        }
    }
    Some(refusal)
}

/// Whether an alternative can be paid beside the other costs of the `spell`, a face and its casting
/// options, or alone for an ability. It must leave enough life to pay for the targets being tried.
/// An object pays for one part only, so a spell that forages and exiles two cards as its
/// alternative takes five (see [CR 601.2h]): "Partial payments are not allowed."
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
fn eligible<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    spell: Option<(&Face, Castings)>,
    cost: &'static Cost,
    life: u8,
) -> bool {
    let payable = match spell {
        Some((face, costs)) => {
            super::parts::alternative_payable(s, t, player, slot, face, costs, cost)
        }
        None => parts_payable(s, t, player, slot, cost, s.words_as_spell(slot)),
    };
    payable
        && (life == 0
            || cost.parts().iter().all(|part| {
                if let CostPart::Life(n) = part {
                    life::can_pay_to_cast(s, t, player, n.saturating_add(life))
                } else {
                    true
                }
            }))
}

fn least_alternative<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    spell: Option<(&Face, Castings)>,
    alternatives: &'static [Cost],
    life: u8,
) -> Option<u8> {
    (0u8..)
        .zip(alternatives)
        .filter(|(_, cost)| eligible(s, t, player, slot, spell, cost, life))
        .min_by_key(|(_, cost)| (cost.mana.mana_value(), super::owed::life_of(cost, 0)))
        .map(|(index, _)| index)
}

/// The life that the alternative with the least mana takes, of the choice of costs among `parts`,
/// a spell's or an ability's of the object in `slot`: what the check of whether `player` can pay
/// the rest leaves for it. `spell` is the face and casting options of a spell. The targets add
/// `life`. 0 with no such choice.
pub(super) fn life_of_least<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    spell: Option<(&Face, Castings)>,
    parts: &'static [CostPart],
    life: u8,
) -> u16 {
    if !t.can(Capability::CostChoices) {
        return 0;
    }
    let alternatives = among(parts);
    least_alternative(s, t, player, slot, spell, alternatives, life).map_or(0, |index| {
        super::owed::life_of(&alternatives[usize::from(index)], 0)
    })
}

/// The least mana among the alternatives of the choice of costs of `ability`, as for a spell
/// ([`spell_refusal`]), added to its printed mana `cost`.
#[cold]
#[inline(never)]
pub(super) fn least_ability_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &crate::card::Ability,
    cost: ManaCost,
) -> ManaCost {
    let alternatives = among(ability.cost().parts());
    let words = s.words_of(slot);
    alternatives
        .iter()
        .filter(|alternative| parts_payable(s, t, player, slot, alternative, words))
        .map(|alternative| alternative.mana)
        .min_by_key(|mana| mana.mana_value())
        .map_or(ManaCost::generic(u8::MAX), |mana| cost.plus(mana))
}

/// Whether the spell or ability being cast by `c` still has its choice of costs to make.
#[inline]
pub(super) fn pending<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> bool {
    c.cost_choice().is_none()
        && !c.pays_nothing()
        && (t.can(Capability::CostChoices) && !of_entry(t, top(s)).is_empty()
            || beside_nothing(s, t, top(s)).is_some())
}

/// Makes the choice of costs where it has one answer, and otherwise asks it
/// ([`CastStep::CostChoice`]). The caller goes on to the total cost once it is made.
#[cold]
#[inline(never)]
pub(super) fn settle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
) -> Result<bool, Full> {
    let options = options(s, t, c)?;
    if let [Opt::Number(only)] = options.as_slice() {
        choose(s, t, c, only.to_u8_saturating())?;
        return Ok(true);
    }
    c.step = CastStep::CostChoice;
    s.ask(Pending::Casting(*c));
    Ok(false)
}

/// Keeps in `c` that the alternative at `index` is paid.
fn choose<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    index: u8,
) -> Result<(), Full> {
    let alternatives = of_entry(t, top(s)).len();
    if beside_nothing(s, t, top(s)).is_none() {
        c.choose_cost(index);
    } else if usize::from(index) == alternatives {
        c.pay_nothing();
        super::costs::lock_reduction(s, t, c)?;
    } else if alternatives > 0 {
        c.choose_cost(index);
    }
    Ok(())
}

/// The answers to [`CastStep::CostChoice`]: the index of each alternative whose parts the
/// player can pay and whose mana, with the rest of the total cost, they can pay too.
fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let entry = top(s);
    let alternatives = of_entry(t, entry);
    let itself = entry
        .object()
        .expect("a spell's card or an ability's source")
        .slot;
    let words = s.entry_words(entry);
    let payability = Payability::of(s, t, entry);
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let printed = beside_nothing(s, t, entry);
    if let Some(printed) = printed
        && alternatives.is_empty()
    {
        // The activation was offered as payable for {0}.
        out.push(Opt::Number(L::Count::from(0)))?;
        let ability = entry.ability_in(t).expect("the ability offered {0}");
        debug_assert!(std::ptr::eq(ability.cost(), printed));
        if legal::printed_cost_payable(s, t, c.player, itself, ability, words, entry.x.to_u64())
            && payability.covers(s, t, c, entry, total_cost(s, t, entry, c)?)?
        {
            out.push(Opt::Number(L::Count::from(1)))?;
        }
        return Ok(out);
    }
    for (index, cost) in (0u8..).zip(alternatives) {
        if !entry_can_pay(s, t, c.player, entry, cost) {
            continue;
        }
        let mut chosen = *c;
        chosen.choose_cost(index);
        let total = total_cost(s, t, entry, &chosen)?;
        if payability.covers(s, t, &chosen, entry, total)? {
            out.push(Opt::Number(L::Count::from(index)))?;
        }
    }
    if printed.is_some() {
        // {0} was offered too, after the alternatives.
        let nothing = u8::try_from(alternatives.len()).map_err(|_| Full::here())?;
        out.push(Opt::Number(L::Count::from(nothing)))?;
    }
    if out.is_empty() {
        // The cast was offered as payable, so some answer pays: the checks disagree only
        // where one of them is wrong, and the first alternative is then as good as any.
        out.push(Opt::Number(L::Count::from(0)))?;
    }
    Ok(out)
}

/// The question of [`CastStep::CostChoice`]: which alternative to pay, each an option by its
/// index, as Arena's choice between the costs of a spell such as "blight 2 or pay {1}".
#[cold]
#[inline(never)]
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let mut alternatives = of_entry(t, top(s)).len();
    if beside_nothing(s, t, top(s)).is_some() {
        // {0} beside the alternatives, or beside the printed cost.
        alternatives = alternatives.max(1) + 1;
    }
    let prompt =
        Prompt::new(Purpose::CostChoice).most(u16::try_from(alternatives).unwrap_or(u16::MAX));
    Ok(Decision::options(
        c.player,
        DecisionKind::Mode,
        options(s, t, c)?,
        prompt,
    ))
}

/// Applies the answer to [`CastStep::CostChoice`] and goes on to pay the total cost.
#[cold]
#[inline(never)]
pub(super) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    option: Option<Opt<L>>,
) -> Result<(), Full> {
    let Some(Opt::Number(index)) = option else {
        unreachable!("an alternative's index");
    };
    choose(s, t, &mut c, index.to_u8_saturating())?;
    super::steps::choice_made(s, t, sink, c)
}
