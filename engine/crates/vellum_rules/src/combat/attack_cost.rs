//! Costs to attack (see [CR 508.1d], see [CR 508.1h], see [CR 508.1i], see [CR 508.1j]), as
//! "Creatures can't attack you unless their controller pays {2} for each creature they control
//! that's attacking you." makes one: which picks of the attack declaration can still be paid
//! for, and the payment once the attackers are chosen and tapped.
//!
//! A cost with Phyrexian symbols, as {W/P}, lets the active player pay 2 life for any of them in
//! place of its mana: the total holds each as a symbol of its color, and the tests of what can be
//! paid try each number of them paid with life
//! ([`crate::continuous::combat_rules::phyrexian`]).
//!
//! The total is fixed once the attackers are chosen and is paid after they tap, so a chosen
//! attacker without vigilance can't tap for mana to pay it. An attacker is offered only while
//! the total for it and those already chosen can be paid without the chosen attackers that
//! will tap. Attacking a planeswalker costs nothing unless a cost names planeswalkers too, so
//! while the defending player controls one that is free the test is made of attacking the
//! player instead.
//!
//! With more than one defending player, each player's cost applies only to the creatures
//! attacking that player (see CR 802.3a). A cost that names planeswalkers too also gives one
//! defending player targets of different costs: themself and their planeswalkers. The total paid
//! and the targets offered to each attacker are exact. The test of which creatures may attack at
//! all counts the creatures attacking already at the cost of the target each attacks, and each
//! creature added at the cheapest target's cost, a player whose attack costs nothing being a
//! free target as an untaxed planeswalker is. Where no target's cost is the easiest to pay (as {W} and {U} are not), it
//! uses the dearest instead: it may then refuse an attack that could be paid, but never offers
//! one that can't.
//!
//! Every function here is reached only in a game with [`Capability::CombatRequirements`] and
//! is out of line.
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//! [CR 508.1i]: https://yawgatog.com/resources/magic-rules/#R5081i
//! [CR 508.1j]: https://yawgatog.com/resources/magic-rules/#R5081j
//!
//! Implements: none. The combat module declares the rules of declaring attackers.

mod affordable;
mod with_life;
pub(super) use affordable::affordable;

use vellum_card::{Hybrid, ManaCost};
use vellum_kernel::Number as _;

use super::crowded::{in_force, room_at};
use super::unattackable::limits_possible;
use crate::bitboard::Bitboard;
use crate::card::{AbilityKind, Keywords, Types};
use crate::casting::color_for_life::special;
use crate::continuous::combat_rules::phyrexian::{
    attack_life_symbols, attack_life_symbols_of, phyrexian_attack_possible,
};
use crate::continuous::combat_rules::{
    any_combat_cost_on, attack_cost, attack_cost_of, combat_cost_on, combat_cost_on_possible,
    planeswalker_attack_cost, planeswalkers_may_cost, tax_per_counter, tax_per_counter_in_force,
    tax_per_counter_possible, times,
};
use crate::decision::{Decision, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::mana::{self, Funds};
use crate::objects::face_down;
use crate::profile::Payment;
use crate::replacement::event::Sink;
use crate::state::{AttackTarget, ColorForLife, Pending, RuleKind, State};
use crate::table::{Capability, GameTable};
use with_life::pays_total;
pub(crate) use with_life::phyrexian_owed;

/// The cost to attack in force this declaration, with what the active player could pay it
/// with, found once for the many tests of one decision.
#[derive(Clone, Copy, Debug)]
pub(super) struct AttackCosts<L: Layout> {
    /// What one creature attacking the defending player costs: never zero. With targets of
    /// different costs ([`several_costs`]), what one more attacker costs: the cheapest of their
    /// costs, or the dearest where none is the easiest to pay ([`easiest`]).
    per: ManaCost,
    /// With targets of different costs, how many creatures attack one that may cost something
    /// already and what they owe together, which [`AttackCosts::pays`] counts in place of `per`
    /// for each of them.
    declared: Option<(u64, ManaCost<L::Mana>)>,
    /// What one more attacker costs and the Phyrexian symbols of that: of the one defending player,
    /// or with targets of different costs, of the target with the most such symbols, which life may
    /// make the one to pay where `per` can't be paid. `None` where no cost has any.
    life: Option<(ManaCost, ManaCost)>,
    /// Whether some target costs nothing to attack: a planeswalker no cost names, a battle, or
    /// one of several defending players.
    walker: bool,
    /// The active player's pool and untapped sources.
    funds: Funds<L>,
}

/// The contribution to the attack payment a creature loses by tapping to attack.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum AttackSource {
    Plain {
        kinds: u8,
        amount: u8,
    },
    /// Payability can depend on more than the amount and kinds of mana this source makes.
    Rich,
}

impl<L: Layout> AttackCosts<L> {
    /// The cost in force, or `None` if attacking costs nothing.
    #[cold]
    #[inline(never)]
    pub(super) fn of(s: &State<L>, t: &GameTable) -> Result<Option<AttackCosts<L>>, Full> {
        if t.rules_of(RuleKind::AttackCost).is_empty()
            && !any_combat_cost_on(s, t, s.turn().active())
        {
            return Ok(None);
        }
        if several_costs(s, t) {
            return Self::of_several(s, t);
        }
        let Some(defending) = defending(s) else {
            return Ok(None);
        };
        let per = attack_cost(s, t, defending)?;
        if per.is_zero() {
            return Ok(None);
        }
        let life = attack_life_symbols(s, t, defending, false)?;
        Ok(Some(AttackCosts {
            per,
            life: (!life.is_zero()).then_some((per, life)),
            walker: controls_planeswalker(s, t, defending) || protects_battle(s, defending),
            declared: None,
            funds: Funds::of(s, t, s.turn().active())?,
        }))
    }

    /// [`AttackCosts::of`] with targets of different costs ([`several_costs`]).
    fn of_several(s: &State<L>, t: &GameTable) -> Result<Option<AttackCosts<L>>, Full> {
        let mut dearest = ManaCost::NONE;
        // Each player's own cost and that of the planeswalkers they control.
        let mut costs: L::Queue<ManaCost, { 2 * Seat::MAX }> = Default::default();
        let mut walker = false;
        let mut life: Option<(ManaCost, ManaCost)> = None;
        let mut richest = |cost: ManaCost, symbols: ManaCost| {
            if !symbols.is_zero()
                && life.is_none_or(|(_, most)| symbols.mana_value() > most.mana_value())
            {
                life = Some((cost, symbols));
            }
        };
        for player in s.defending_players().in_seat_order() {
            let cost = attack_cost(s, t, player)?;
            walker |= cost.is_zero();
            if cost.mana_value() > dearest.mana_value() {
                dearest = cost;
            }
            costs.push_bounded(cost);
            richest(cost, attack_life_symbols(s, t, player, false)?);
            if controls_planeswalker(s, t, player) {
                let cost = planeswalker_attack_cost(s, t, player)?;
                walker |= cost.is_zero();
                // A cost may name planeswalkers alone.
                if cost.mana_value() > dearest.mana_value() {
                    dearest = cost;
                }
                costs.push_bounded(cost);
                richest(cost, attack_life_symbols(s, t, player, true)?);
            }
            walker |= protects_battle(s, player);
        }
        let has_on = any_combat_cost_on(s, t, s.turn().active()) || tax_per_counter_in_force(s, t);
        if dearest.is_zero() && !has_on {
            return Ok(None);
        }
        let per = if dearest.is_zero() {
            ManaCost::NONE
        } else {
            easiest(costs.as_slice()).unwrap_or(dearest)
        };
        let attackers = attacking(s);
        Ok(Some(AttackCosts {
            per,
            walker,
            life,
            declared: Some((
                attacking_at_a_cost(s, t, attackers),
                total(s, t, attackers)?,
            )),
            funds: Funds::of(s, t, s.turn().active())?,
        }))
    }

    /// Whether a requirement to attack is waived for every creature (see [CR 508.1d]): "If a
    /// creature can't attack unless a player pays a cost, that player is not required to pay
    /// that cost, even if attacking with that creature would increase the number of
    /// requirements being obeyed." While some target is free, as a planeswalker no cost names
    /// is, each creature can attack it without paying, so the requirements stand.
    ///
    /// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
    pub(super) fn waives(&self) -> bool {
        !self.walker
    }

    /// Whether each creature declared from now on would pay a cost: there is no free target to
    /// attack instead.
    pub(super) fn new_attackers_pay(&self) -> bool {
        !self.walker
    }

    /// Whether the targets may differ in cost ([`several_costs`]), so a creature that may attack
    /// at one's cost may be unable to attack another.
    pub(super) fn differ(&self) -> bool {
        self.declared.is_some()
    }

    /// Whether the active player can pay for `n` creatures attacking at a cost when
    /// `attackers` are the creatures attacking: those of them without vigilance will be tapped
    /// before the cost is paid (see [CR 508.1f]): "The active player taps the chosen creatures."
    ///
    /// [CR 508.1f]: https://yawgatog.com/resources/magic-rules/#R5081f
    pub(super) fn pays(
        &self,
        s: &State<L>,
        t: &GameTable,
        n: u64,
        attackers: Bitboard<L::Slot>,
    ) -> Result<bool, Full> {
        if n == 0 && self.declared.is_none_or(|(_, owed)| owed.is_zero()) {
            return Ok(true);
        }
        if self.pays_with(s, t, self.per, ManaCost::NONE, n, attackers)? {
            return Ok(true);
        }
        match self.life {
            Some((per, life)) => self.pays_with(s, t, per, life, n, attackers),
            None => Ok(false),
        }
    }

    /// Groups creatures that will tap as they attack by their contribution to payment. A
    /// generic cost only cares how much mana they make. With priced or changed sources, the
    /// caller groups only interchangeable permanents.
    pub(super) fn tapped_source(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
    ) -> Option<AttackSource> {
        if s.derived(slot).keywords.contains(Keywords::VIGILANCE) {
            return None;
        }
        if t.can_either(Capability::PricedMana, Capability::ManaChanges) {
            return (s.intrinsic_mana(t, slot) != 0
                || s.abilities(t, slot)
                    .any(|(_, ability)| ability.kind() == AbilityKind::Mana))
            .then_some(AttackSource::Rich);
        }
        let (kinds, amount) = self.funds.plain_source_capacity(s, t, slot)?;
        Some(AttackSource::Plain {
            kinds: if self.per.symbol_count() == 0 {
                0
            } else {
                kinds
            },
            amount,
        })
    }
}

/// Of `costs`, the nonzero one that is no harder to pay than any other: no more of each color
/// and no greater mana value, so that any mana that pays another pays it. `None` where none is
/// (as of {W} and {U}), or where one has hybrid or {X} symbols.
fn easiest(costs: &[ManaCost]) -> Option<ManaCost> {
    let plain = |c: &ManaCost| c.x == 0 && c.hybrid == Hybrid::NONE;
    let no_harder = |a: &ManaCost, b: &ManaCost| {
        a.mana_value() <= b.mana_value() && a.symbols.iter().zip(b.symbols).all(|(&x, y)| x <= y)
    };
    let nonzero = || costs.iter().filter(|c| !c.is_zero());
    if !nonzero().all(plain) {
        return None;
    }
    nonzero()
        .find(|a| nonzero().all(|b| no_harder(a, b)))
        .copied()
}

/// The defending player: in a two-player game, the one player who isn't active.
fn defending<L: Layout>(s: &State<L>) -> Option<Seat> {
    s.players_in_turn_order(s.defending_players()).next()
}

/// Whether what a creature attacks may differ in cost: with several defending players, or in a
/// game with a cost that names planeswalkers too, which some other cost may not, or with a
/// planeswalker that few creatures can attack, so that only those attack for free.
fn several_costs<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    s.defending_players().count() > 1
        || planeswalkers_may_cost(t)
        || limits_possible(t)
        || combat_cost_on_possible(t)
}

/// Whether `player` controls a planeswalker that can be attacked, which creatures may attack
/// instead of them ([`super::attack_targets`]). One that is a battle too is attacked as a battle.
fn controls_planeswalker<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    s.permanents_with_derived().any(|(slot, d)| {
        d.controller == player
            && d.types.contains(Types::PLANESWALKER)
            && !d.types.contains(Types::BATTLE)
            && !super::cant_be_attacked(s, t, slot)
    })
}

/// Whether `player` protects a battle, which creatures may attack instead of them at no cost.
fn protects_battle<L: Layout>(s: &State<L>, player: Seat) -> bool {
    s.permanents_with_derived()
        .any(|(slot, d)| d.types.contains(Types::BATTLE) && s.protector(slot) == Some(player))
}

/// Of `attackers`, those that will be tapped as they attack: the ones without vigilance
/// (see [CR 702.20b]): "Attacking doesn't cause creatures with vigilance to tap."
///
/// [CR 702.20b]: https://yawgatog.com/resources/magic-rules/#R70220b
pub(super) fn tapping<L: Layout>(s: &State<L>, attackers: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
    attackers.filter(|slot| !s.derived(slot).keywords.contains(Keywords::VIGILANCE))
}

/// The creatures attacking what may cost something: the defending player itself, and a
/// planeswalker in a game with a cost that names those too. Stacked tokens are counted by their
/// multiplicity.
pub(super) fn attacking_at_a_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attackers: Bitboard<L::Slot>,
) -> u64 {
    let walkers = planeswalkers_may_cost(t);
    let has_on = combat_cost_on_possible(t);
    let paying = attackers.filter(|slot| {
        if has_on && combat_cost_on(s, t, slot).map_or(true, |cost| !cost.is_zero()) {
            return true;
        }
        match s.object(slot).attack_target() {
            // A player who left as attackers were declared costs nothing to attack.
            Some(AttackTarget::Player(player)) => s.players().contains(player),
            Some(AttackTarget::Planeswalker(_)) => walkers,
            Some(
                AttackTarget::Battle(_)
                | AttackTarget::Removed
                | AttackTarget::RemovedPlaneswalker(_),
            )
            | None => false,
        }
    });
    s.count_objects(paying)
}

/// The creatures attacking.
#[inline]
pub(super) fn attacking<L: Layout>(s: &State<L>) -> Bitboard<L::Slot> {
    (s.battlefield().iter())
        .copied()
        .filter(|&slot| s.object(slot).is_attacking())
        .collect()
}

/// Removes attacking the defending player from `targets`, what the creature just chosen may
/// attack, when the cost for it and the others attacking that player can't be paid. It is
/// offered only while the defending player controls a planeswalker: the creature was offered
/// because it could attack that for free. With targets of different costs, each is checked on
/// its own ([`keep_targets_payable_for`]).
#[cold]
#[inline(never)]
pub(super) fn keep_payable_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    targets: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if several_costs(s, t) {
        return keep_payable_of_several(s, t, targets);
    }
    let Some(costs) = AttackCosts::of(s, t)? else {
        return Ok(());
    };
    // The creature just chosen attacks the player until another target is chosen for it.
    let attackers = attacking(s);
    if costs.pays(s, t, attacking_at_a_cost(s, t, attackers), attackers)? {
        return Ok(());
    }
    let mut kept: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for &opt in targets.as_slice() {
        if opt != Opt::Defender(None) {
            kept.push(opt)?;
        }
    }
    *targets = kept;
    Ok(())
}

/// Of the targets offered to the creature just chosen, keeps those the active player can pay
/// to attack, with the other attackers attacking what they attack now, where the targets may
/// differ in cost ([`several_costs`]). Each player's cost counts only the creatures attacking that
/// player (see CR 802.3a). The creature just chosen attacks the first defending player in turn
/// order until its target is chosen.
#[cold]
#[inline(never)]
fn keep_payable_of_several<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    targets: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if t.rules_of(RuleKind::AttackCost).is_empty() && !combat_cost_on_possible(t) {
        return Ok(());
    }
    let Pending::DeclareAttackers {
        attacker: Some(chosen),
        ..
    } = *s.pending()
    else {
        return Ok(());
    };
    keep_targets_payable_for(s, t, chosen, targets)
}

/// Of `targets`, keeps those the active player can pay for the creature in `chosen` to attack,
/// whether it is declared yet or not, with the other attackers attacking what they attack now
/// ([`keep_payable_of_several`]). One that costs nothing stays. A lone creature that can't attack
/// alone keeps a target only if some other creature could still be paid for beside it, so that the
/// declaration can be finished (see [CR 508.1c]).
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
#[cold]
#[inline(never)]
pub(super) fn keep_targets_payable_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    chosen: L::Slot,
    targets: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let mut attackers = attacking(s);
    attackers.insert(chosen);
    let funds = Funds::<L>::of(s, t, s.turn().active())?;
    let needs_company = !t.rules_of(RuleKind::Alone).is_empty()
        && s.count_objects(attackers) == 1
        && (super::requirements::cant_attack_alone(s, t, chosen)
            || super::requirements::needs_greater_power_to_attack(s, t, chosen));
    let mut kept: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for &opt in targets.as_slice() {
        let target = target_of(s, opt);
        if pays_attacking(s, t, &funds, attackers, chosen, target)?
            && (!needs_company || pays_for_company(s, t, &funds, chosen, target)?)
            // While a player has room for only so many, `requirements::keep_targets` weighs it.
            && !(limits_possible(t)
                && !in_force(s, t)
                && super::requirements::leaves_a_requirement(s, t, chosen, target)?)
        {
            kept.push(opt)?;
        }
    }
    *targets = kept;
    Ok(())
}

/// Whether `funds` pay for the creature in `chosen`, the only attacker, to attack `target` and for
/// some other creature to attack something it may.
#[cold]
#[inline(never)]
fn pays_for_company<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    chosen: L::Slot,
    target: AttackTarget<L>,
) -> Result<bool, Full> {
    let alone = Bitboard::single(chosen);
    let moved = Some((chosen, target));
    let owed = total_with(s, t, alone, moved, Summed::Mana)?;
    let life = total_with(s, t, alone, moved, Summed::Life)?;
    let needs_greater = super::requirements::needs_greater_power_to_attack(s, t, chosen);
    let chosen_power = if needs_greater {
        s.power(t, chosen).to_i64()
    } else {
        0
    };
    for other in super::eligible_attackers::<L, false>(s, t).filter(|&slot| {
        slot != chosen
            && super::requirements::may_join(s, t, alone, slot)
            && (!needs_greater
                || (!super::requirements::needs_greater_power_to_attack(s, t, slot)
                    && s.power(t, slot).to_i64() > chosen_power))
    }) {
        let mut both = alone;
        both.insert(other);
        for &opt in super::attackable::targets(s, t, other)?.as_slice() {
            let place = target_of(s, opt);
            // The creature in `chosen` may take the last room at a planeswalker or a player.
            if place == target && room_at(s, t, place).is_some_and(|room| room < 2) {
                continue;
            }
            let more = plus(
                times(attack_cost_of(s, t, place)?, 1)?,
                times(combat_cost_on(s, t, other)?, 1)?,
            )?;
            let tax = tax_per_counter(s, t, other, place)?;
            let more = plus(more, times(ManaCost::generic(1), tax)?)?;
            let total = plus(owed, more)?;
            let life = plus(life, times(attack_life_symbols_of(s, t, place)?, 1)?)?;
            if pays_total(s, t, funds, (total, life), tapping(s, both))? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Whether the active player can pay for the creature in `chosen` to attack what `first`, a
/// declared attacker, attacks, as it joins that creature's band (see CR 702.22d: "All creatures
/// in an attacking band must attack the same player, planeswalker, or battle.").
pub(super) fn pays_to_join<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    chosen: L::Slot,
    first: L::Slot,
) -> Result<bool, Full> {
    let Some(target) = s.object(first).attack_target() else {
        return Ok(true);
    };
    let mut attackers = attacking(s);
    attackers.insert(chosen);
    let funds = Funds::<L>::of(s, t, s.turn().active())?;
    pays_attacking(s, t, &funds, attackers, chosen, target)
}

/// Whether `funds` pay for the creature in `chosen`, one of `attackers`, to attack `target`,
/// with the others attacking what they attack now. True of a target that costs nothing.
fn pays_attacking<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    attackers: Bitboard<L::Slot>,
    chosen: L::Slot,
    target: AttackTarget<L>,
) -> Result<bool, Full> {
    let moved = Some((chosen, target));
    let owed = total_with(s, t, attackers, moved, Summed::Mana)?;
    if owed.is_zero() {
        return Ok(true);
    }
    let life = total_with(s, t, attackers, moved, Summed::Life)?;
    pays_total(s, t, funds, (owed, life), tapping(s, attackers))
}

/// What a creature attacks that is given `opt`, one of [`super::attack_targets`].
pub(super) fn target_of<L: Layout>(s: &State<L>, opt: Opt<L>) -> AttackTarget<L> {
    if let Opt::AttackPlayer(player) = opt {
        AttackTarget::Player(player)
    } else if let Opt::Defender(Some(slot)) = opt {
        super::battles::attacked(s, slot)
    } else {
        // `Opt::Defender(None)`, the one defending player.
        defending(s).map_or(AttackTarget::Removed, AttackTarget::Player)
    }
}

/// The total cost to attack for the creatures declared, all now chosen (see [CR 508.1h]): what
/// one creature attacking each target costs, once for each creature attacking it
/// (see CR 802.3a).
///
/// [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
#[cold]
#[inline(never)]
pub(super) fn total<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attackers: Bitboard<L::Slot>,
) -> Result<ManaCost<L::Mana>, Full> {
    total_with(s, t, attackers, None, Summed::Mana)
}

/// What of the costs to attack [`total_with`] sums.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Summed {
    /// All of each cost, its Phyrexian symbols as symbols of their color.
    Mana,
    /// The Phyrexian symbols alone, which life may pay.
    Life,
}

/// [`total`] with `moved`, a creature of `attackers` and a target, counted as attacking that
/// target whatever it attacks now.
fn total_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attackers: Bitboard<L::Slot>,
    moved: Option<(L::Slot, AttackTarget<L>)>,
    summed: Summed,
) -> Result<ManaCost<L::Mana>, Full> {
    let mut sum = ManaCost {
        generic: L::Mana::ZERO,
        symbols: [0; 6],
        x: 0,
        hybrid: Hybrid::NONE,
    };
    if summed == Summed::Life && !phyrexian_attack_possible(t) {
        return Ok(sum);
    }
    let walkers = planeswalkers_may_cost(t);
    let target = |slot| match moved {
        Some((chosen, to)) if chosen == slot => Some(to),
        _ => s.object(slot).attack_target(),
    };
    // Of a stack of tokens that cost something of their own, one attacks at a time.
    let left_behind = match moved {
        Some((chosen, _))
            if !s.object(chosen).is_attacking() && attacks_one_by_one(s, t, chosen) =>
        {
            Some((chosen, s.multiplicity(chosen).saturating_sub(1)))
        }
        _ => None,
    };
    let count = |facing: Bitboard<L::Slot>| {
        let staying = left_behind.map_or(
            0,
            |(chosen, rest)| {
                if facing.contains(chosen) { rest } else { 0 }
            },
        );
        s.count_objects(facing) - staying
    };
    for player in s.players_in_turn_order(s.defending_players()) {
        let facing = attackers
            .filter(|slot| matches!(target(slot), Some(AttackTarget::Player(p)) if p == player));
        let n = count(facing);
        if n > 0 {
            let cost = match summed {
                Summed::Mana => attack_cost(s, t, player)?,
                Summed::Life => attack_life_symbols(s, t, player, false)?,
            };
            sum = plus(sum, times(cost, n)?)?;
        }
        if walkers {
            let facing = attackers.filter(
                |slot| matches!(target(slot), Some(AttackTarget::Planeswalker(w)) if s.controller(w) == player),
            );
            let n = count(facing);
            if n > 0 {
                let cost = match summed {
                    Summed::Mana => planeswalker_attack_cost(s, t, player)?,
                    Summed::Life => attack_life_symbols(s, t, player, true)?,
                };
                sum = plus(sum, times(cost, n)?)?;
            }
        }
    }
    // No cost that a creature makes to attack with it, or owes for its counters, has a Phyrexian
    // symbol.
    let taxed = tax_per_counter_possible(t);
    if summed == Summed::Mana && (taxed || combat_cost_on_possible(t)) {
        for &slot in s.battlefield() {
            if !attackers.contains(slot) {
                continue;
            }
            let on = combat_cost_on(s, t, slot)?;
            let tax = match target(slot) {
                Some(attacked) if taxed => tax_per_counter(s, t, slot, attacked)?,
                _ => 0,
            };
            if !on.is_zero() || tax > 0 {
                let count = match moved {
                    Some((chosen, _)) if chosen == slot && !s.object(slot).is_attacking() => 1,
                    _ => s.multiplicity(slot),
                };
                sum = plus(sum, times(on, count)?)?;
                let tax = tax.checked_mul(count).ok_or(Full::here())?;
                sum = plus(sum, times(ManaCost::generic(1), tax)?)?;
            }
        }
    }
    Ok(sum)
}

/// Whether the creature in `slot` costs mana of its own to attack with, for itself or for its
/// counters, or may owe mana wherever it attacks because it is barred from what is free. The
/// declaration of attackers prices one of a stack of such tokens and never offers the whole stack.
pub(super) fn attacks_one_by_one<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    combat_cost_on(s, t, slot).map_or(true, |cost| !cost.is_zero())
        || super::attackable::owes_for_counters(s, t, slot)
        || (!t.rules_of(RuleKind::AttackCost).is_empty()
            && !super::attackable::barred(s, t, slot).is_empty())
}

/// Two totals of costs to attack together. [`Full`] if a fixed layout can't count the sum.
pub(super) fn plus<N: vellum_kernel::UnsignedNumber>(
    a: ManaCost<N>,
    b: ManaCost<N>,
) -> Result<ManaCost<N>, Full> {
    let (hybrid, more) = a.hybrid_plus(&b);
    let generic = a
        .generic
        .to_u64()
        .checked_add(b.generic.to_u64())
        .and_then(|generic| generic.checked_add(more.into()))
        .and_then(N::try_from_u64)
        .ok_or(Full::here())?;
    let mut symbols = a.symbols;
    for (sum, &more) in symbols.iter_mut().zip(b.symbols.iter()) {
        *sum = sum.checked_add(more).ok_or(Full::here())?;
    }
    Ok(ManaCost {
        generic,
        symbols,
        x: 0,
        hybrid,
    })
}

/// Pays the total cost to attack, once the attackers have tapped, then announces the attack;
/// or asks how to pay it, and announces the attack once it is paid ([`pay`]). What the attackers
/// cost besides mana is paid after the mana ([`super::attack_parts`]).
#[cold]
#[inline(never)]
pub(super) fn pay_then_announce<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let attackers = attacking(s);
    let owed = total(s, t, attackers)?;
    if owed.is_zero() {
        return super::attack_parts::pay_then_announce(s, t, sink, attackers);
    }
    let paying = ColorForLife::Attacking { cost: owed };
    let Some(paid) = special::before(s, t, paying)? else {
        return Ok(());
    };
    let owed = paid.left_of(owed);
    if !owed.is_zero() && !begin_payment(s, t, sink, owed)? {
        return Ok(());
    }
    super::attack_parts::pay_then_announce(s, t, sink, attacking(s))
}

/// Pays `owed`, what is left of the total cost to attack once the active player answered how many of
/// its symbols they pay with life, and announces the attack.
pub(crate) fn pay_rest<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    owed: ManaCost<L::Mana>,
) -> Result<(), Full> {
    if owed.is_zero() || begin_payment(s, t, sink, owed)? {
        announce_paid(s, t, sink)
    } else {
        Ok(())
    }
}

/// Finishes the declaration of attackers once an answer has paid the last of its mana.
fn announce_paid<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    s.settle_question();
    sink.together();
    let declared = super::attack_parts::pay_then_announce(s, t, sink, attacking(s));
    sink.apart();
    declared
}

/// Begins paying the total cost to attack, `owed`, after the attackers have tapped
/// (see [CR 508.1i]): "If any of the costs require mana, the active player then has a chance
/// to activate mana abilities", and (see [CR 508.1j]) "Once the player has enough mana in their
/// mana pool, they pay all costs in any order." One plan is paid without asking; several, or
/// paying by hand, are asked one answer at a time. Returns whether all of it is paid.
#[cold]
#[inline(never)]
fn begin_payment<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    owed: ManaCost<L::Mana>,
) -> Result<bool, Full> {
    let player = s.turn().active();
    if s.profile().payment != Payment::Manual {
        let greedy = s.profile().payment == Payment::Greedy;
        let mut as_paid = owed;
        let plans = face_down::plans(
            s,
            t,
            sink,
            player,
            &mut as_paid,
            greedy,
            mana::Paying::NOTHING,
        )?;
        debug_assert!(!plans.is_empty(), "an attack offered is paid for");
        if let Some(plan) = plans.only()
            && !crate::turn::stops::asks_payment(s, player)
        {
            face_down::pay_plan(s, t, sink, player, as_paid, plan, mana::Paying::NOTHING)?;
            return Ok(true);
        }
    }
    s.ask(Pending::PayingToAttack { remaining: owed });
    Ok(false)
}

/// The question of paying what is left of the cost to attack, `remaining`: a plan, or under
/// manual payment the next source (§10).
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    remaining: ManaCost<L::Mana>,
) -> Result<Decision<L>, Full> {
    face_down::special_action_payment(
        s,
        t,
        sink,
        s.turn().active(),
        remaining,
        mana::Paying::NOTHING,
    )
}

/// Applies an answer to the question of paying the cost to attack, then finishes the
/// declaration once all of it is paid.
#[cold]
#[inline(never)]
pub(crate) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    remaining: ManaCost<L::Mana>,
    option: Opt<L>,
) -> Result<(), Full> {
    let player = s.turn().active();
    let remaining =
        face_down::pay_mana(s, t, sink, player, remaining, option, mana::Paying::NOTHING)?;
    if remaining.is_zero() {
        announce_paid(s, t, sink)
    } else {
        s.ask(Pending::PayingToAttack { remaining });
        Ok(())
    }
}

/// Whether some card of the game may make attacking cost something: one test of the
/// capability every combat rule sets, so a game with none asks nothing more. The cost itself
/// is found out of line ([`AttackCosts::of`], [`total`]).
#[inline]
pub(super) fn possible(t: &GameTable) -> bool {
    t.can(Capability::CombatRequirements)
}
