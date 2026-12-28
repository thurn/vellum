//! Enumerating reference for combat requirements and restrictions (see [CR 508.1c], see
//! [CR 508.1d], see [CR 509.1b], see [CR 509.1c], see [CR 702.111b]).
//!
//! For boards of at most six creatures a side, enumerates every complete declaration from first
//! principles, keeps the legal ones that obey the most requirements, and checks that the picks
//! offered by `combat::attack_decision` and `combat::block_decision` match them. It shares no
//! code with `combat::requirements`, which finds the most requirements by a pruned search. It
//! does read the same inputs as that search: the rules about each creature and player
//! (`combat_rules_on`, `combat_rules_for`), whether one creature can block another
//! (`combat::can_block`, `rule_change::cant_block`, `blocks_only_allows`), and the cost to attack
//! (`attack_cost`) and to block (`block_cost`). When the game's cards have priced mana abilities or change what a mana
//! ability produces, [`reference_payment`] checks every sequence of mana abilities.
//! `tests/rules.rs` tests the underlying combat rules directly.
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//! [CR 702.111b]: https://yawgatog.com/resources/magic-rules/#R702111b
//!
//! Implements: none. Reference enumeration for combat requirements and restrictions.

use super::{check, payment::reference_payment};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::ManaCost;
use crate::card::{Keywords, Types};
use crate::combat;
use crate::casting::color_for_life;
use crate::continuous::combat_rules::phyrexian::{attack_life_symbols, attack_life_symbols_of};
use crate::continuous::combat_rules::{
    add_checked, attack_cost, attack_cost_of, attacks_for_free, combat_cost_on, combat_rules_for,
    combat_rules_on, defender_stops, tax_per_counter, tax_per_counter_possible,
};
use crate::continuous::rule_change;
use crate::decision::{Candidates, Opt};
use crate::ids::Seat;
use crate::invariants::{At, Violation};
use crate::layout::{Layout, Queue};
use crate::mana::Paying;
use crate::state::{AttackTarget, Pending, RuleKind, State};
use crate::table::{Capability, GameTable};
use vellum_card::Governed;
use vellum_kernel::Number as _;
use vellum_kernel::decision::interchangeable;

mod blocking;
mod hosts;
mod parts;
mod requirements;
use blocking::BlockEnv;
use requirements::{aimed_requirements, creature_requirements, requirements_among};

const MAX_CREATURES_PER_SIDE: usize = 6;

/// Checks the current combat declaration's offered picks against brute-force enumeration when
/// [`Capability::CombatRequirements`] is set and the board has at most six creatures a side.
pub(crate) fn check_combat<L: Layout>(s: &State<L>, t: &GameTable) -> Result<(), Violation> {
    if !t.can(Capability::CombatRequirements) {
        return Ok(());
    }
    if let Pending::DeclareAttackers { attacker: None, .. } = *s.pending() {
        check_attack_decision(s, t)
    } else if let Pending::DeclareBlockers { blocker, .. } = *s.pending() {
        check_block_decision(s, t, blocker)
    } else {
        Ok(())
    }
}

/// Checks `combat::attack_decision(s, t, None)` against exhaustive enumeration.
fn check_attack_decision<L: Layout>(s: &State<L>, t: &GameTable) -> Result<(), Violation> {
    let active = s.turn().active();
    let mut already = Vec::new();
    let mut eligible = Vec::new();
    let restricted = rule_change::attacks_restricted(t);
    for (slot, d) in s.permanents_with_derived() {
        if d.controller != active || !d.types.contains(Types::CREATURE) {
            continue;
        }
        let o = s.object(slot);
        if o.is_attacking() {
            already.push(slot);
        } else if !o.is_tapped()
            && (!o.is_summoning_sick() || d.keywords.contains(Keywords::HASTE))
            && !defender_stops(s, t, slot)
            && (!restricted || !rule_change::cant_attack(s, t, slot))
        {
            eligible.push(slot);
        }
    }
    if already.len() + eligible.len() > MAX_CREATURES_PER_SIDE {
        return Ok(());
    }

    let Some(maximal) = enumerate_attacks(s, t, &already, &eligible) else {
        return Ok(());
    };
    let Ok(decision) = combat::attack_decision(s, t, None) else {
        return Ok(());
    };
    let Candidates::Options(opts) = decision.candidates else {
        return Ok(());
    };

    let done_offered = opts.as_slice().contains(&Opt::Done);
    let done_legal = maximal.iter().any(|mask| *mask == 0);
    check(
        done_offered == done_legal,
        "attack Opt::Done disagrees with enumerating reference",
        Some(At::Player(active)),
    )?;

    let mut offered_slots = Vec::new();
    for &opt in opts.as_slice() {
        if let Opt::Attack { slot, band: None } = opt {
            offered_slots.push(slot);
        }
    }
    for (i, &slot) in eligible.iter().enumerate() {
        let should_offer = maximal.iter().any(|mask| (mask & (1 << i)) != 0);
        let is_offered = offered_slots
            .iter()
            .any(|&cand| cand == slot || interchangeable(s, cand, slot));
        check(
            is_offered == should_offer,
            "attack candidate disagrees with enumerating reference",
            Some(At::Player(active)),
        )?;
    }
    Ok(())
}

/// The requirements to attack a player the creature in `slot` obeys by attacking: for each
/// goader, one to attack and one to attack a player other than that goader (see CR 701.15b,
/// see CR 701.15c), the same two for each effect that makes them of every creature, and each
/// to attack some players this turn (see CR 508.1d). Attacking a
/// player it costs nothing to attack, and that the creature may attack, obeys those that name
/// that player. It attacks one of the players of `attacking`, or nobody, or a permanent of theirs
/// that it must attack ([`attacks_permanent`]).
fn goad_requirements<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    attacking: PlayerSet,
    whose: PlayerSet,
) -> usize {
    let goaders = s.goaders_of(t, slot);
    let barred = combat::attackable::barred(s, t, slot).unattackable();
    let obeyed = (attacking.in_seat_order())
        .filter(|&p| !barred.contains(p))
        .filter(|&p| attacks_for_free(s, t, slot, AttackTarget::Player(p)).is_ok_and(|free| free))
        .map(|p| {
            goaders.without(p).count()
                + u32::try_from(aimed_requirements(s, t, slot, p))
                    .expect("fewer effects than fit in u32")
                + crate::combat::attacks_player::of_hosts(s, t, slot, Some(p))
                + crate::combat::attacks_others::obeyed_by(s, t, slot, p)
        })
        .max()
        .unwrap_or(0);
    let permanent = attacks_permanent(s, t, slot, whose);
    let others = crate::combat::attacks_others::count(s, t, slot);
    (goaders.count() + others + obeyed.max(permanent)) as usize
}

/// The most requirements to attack one permanent ([`RuleKind::AttacksPermanent`]) that the creature
/// in `slot` obeys by attacking for free a planeswalker of one of the players in `whose`, read of
/// the effects that started them.
fn attacks_permanent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    whose: PlayerSet,
) -> u32 {
    let barred = combat::attackable::barred(s, t, slot);
    let creature = s.object_ref(slot);
    (s.permanents_with_derived())
        .filter(|(walker, d)| {
            whose.contains(d.controller)
                && s.defending_players().contains(d.controller)
                && !barred.players.contains(d.controller)
                && d.types.contains(Types::PLANESWALKER)
                && !d.types.contains(Types::BATTLE)
                && !combat::cant_be_attacked(s, t, *walker)
                && attacks_for_free(s, t, slot, AttackTarget::Planeswalker(*walker))
                    .is_ok_and(|free| free)
        })
        .map(|(walker, _)| {
            let walker = s.object_ref(walker);
            (t.rules_of(RuleKind::AttacksPermanent).iter())
                .flat_map(|id| s.rule_partners(creature, id))
                .map(|partner| u32::from(partner == walker))
                .sum::<u32>()
                + crate::combat::attacks_permanent::of_its_controller(s, t, slot, walker)
        })
        .max()
        .unwrap_or(0)
}

/// Enumerates all subsets of `eligible` (as bitmasks) that form a legal attack declaration
/// obeying the maximum possible number of requirements. A declaration whose cost to attack
/// can't be paid is illegal: creatures added attack a planeswalker, a battle or a player for
/// free if they can, and otherwise whichever defending players make the total payable; the
/// creatures attacking already pay for the player each attacks; and the attackers without
/// vigilance can't tap for mana to pay. `None` where the cost or the mana can't be said.
#[allow(
    clippy::too_many_lines,
    reason = "enumerates all legal attack subsets with every combat restriction"
)]
fn enumerate_attacks<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    already: &[L::Slot],
    eligible: &[L::Slot],
) -> Option<Vec<u8>> {
    let active = s.turn().active();
    let limit = combat_rules_for(s, t, active)
        .common(t.rules_of(RuleKind::CombatLimit))
        .iter()
        .filter_map(|id| {
            if let Governed::CombatLimit { attackers, .. } = t.rule(id).what {
                attackers
            } else {
                None
            }
        })
        .min()
        .unwrap_or(u8::MAX) as usize;

    // The active player refused to pay for more.
    let most_paid = if let Pending::DeclareAttackers { most, .. } = *s.pending() {
        most
    } else {
        u8::MAX
    };
    let affordable = |n: u32| most_paid == u8::MAX || n <= u32::from(most_paid);

    let prices = Prices::of(s, t, already)?;
    let choices: Vec<Vec<Place<L>>> = (eligible.iter())
        .map(|&slot| prices.choices(s, t, slot))
        .collect::<Option<_>>()?;
    let is_alone = |slot: L::Slot| {
        combat_rules_on(s, t, slot)
            .common(t.rules_of(RuleKind::Alone))
            .iter()
            .any(|id| matches!(t.rule(id).what, Governed::Alone { attack: true, .. }))
    };
    let needs_greater = |slot: L::Slot| {
        combat_rules_on(s, t, slot)
            .common(t.rules_of(RuleKind::Alone))
            .iter()
            .any(|id| {
                matches!(
                    t.rule(id).what,
                    Governed::UnlessGreaterPower { attack: true, .. }
                )
            })
    };
    let is_solitary = |slot: L::Slot| {
        combat_rules_on(s, t, slot)
            .common(t.rules_of(RuleKind::Alone))
            .iter()
            .any(|id| matches!(t.rule(id).what, Governed::OnlyAttacksAlone(_)))
    };
    let toll = requirements::all_attack_if_any_does(s, t);
    // A creature that owes a cost wherever it may attack is not required to (see CR 508.1d).
    let reqs = |slot: L::Slot| -> usize {
        let free = |places: Vec<Place<L>>| places.iter().any(|(cost, _)| cost.0.is_zero());
        if parts::owes(s, t, slot) || !prices.choices(s, t, slot).is_some_and(free) {
            return 0;
        }
        creature_requirements(s, t, slot, RuleKind::MustAttack)
            + toll
            + goad_requirements(s, t, slot, s.defending_players(), s.defending_players())
    };

    // Whether the creatures of `mask` can be paid for to attack something, and whether they can with
    // each that is required to attack doing so for free.
    let paid_for = |mask: usize, chosen: &[L::Slot]| -> Option<(bool, bool)> {
        let added = (choices.iter().enumerate())
            .filter(|&(i, _)| (mask & (1 << i)) != 0)
            .map(|(i, places)| (places, reqs(eligible[i]) > 0));
        let (mut paid, mut required_free) = (false, false);
        for (total, free) in prices.totals::<L>(added)? {
            if (!paid || (free && !required_free))
                && (total.0.is_zero()
                    || affordable(total.0.mana_value().into())
                        && pays_to_attack(s, t, chosen, total)?)
            {
                paid = true;
                required_free |= free;
            }
        }
        Some((paid, required_free))
    };

    // The most requirements a declaration can obey with no creature required to pay (see
    // CR 508.1d), and each declaration that can be paid for with how many it obeys.
    let mut best: Option<usize> = None;
    let mut best_without_toll = 0;
    let mut legal: Vec<(u8, usize)> = Vec::new();
    let total_masks = 1usize << eligible.len();
    for mask in 0..total_masks {
        let mut chosen: Vec<L::Slot> = already.to_vec();
        for (i, &slot) in eligible.iter().enumerate() {
            if (mask & (1 << i)) != 0 {
                chosen.push(slot);
            }
        }
        if chosen.len() > limit {
            continue;
        }
        if chosen.len() == 1 && is_alone(chosen[0]) {
            continue;
        }
        if chosen.iter().any(|&slot| needs_greater(slot)) {
            let max_power = chosen.iter().map(|&slot| s.power(t, slot).to_i64()).max();
            if chosen
                .iter()
                .filter(|&&slot| needs_greater(slot))
                .any(|&slot| max_power.is_none_or(|m| m <= s.power(t, slot).to_i64()))
            {
                continue;
            }
        }
        if chosen.len() > 1 && chosen.iter().any(|&slot| is_solitary(slot)) {
            continue;
        }
        let (paid, required_free) = paid_for(mask, &chosen)?;
        if !paid || !affordable(parts::owed(s, t, &chosen)) || !parts::payable(s, t, &chosen) {
            continue;
        }
        // No creature that owes a cost has to attack for another's requirement either.
        let required_free =
            required_free && !(chosen[already.len()..].iter()).any(|&c| parts::owes(s, t, c));
        let of_each: Vec<usize> = chosen.iter().map(|&c| reqs(c)).collect();
        let obeyed = hosts::obeyed(s, t, already, &chosen[already.len()..], &of_each);
        legal.push((u8::try_from(mask).expect("at most 6 creatures"), obeyed));
        if required_free {
            best = best.max(Some(obeyed));
            // Every creature required at all has these requirements, which no attack at all obeys.
            let tolls = toll * of_each.iter().filter(|&&of| of > 0).count();
            best_without_toll = best_without_toll.max(obeyed - tolls);
        }
    }
    let nobody_attacks = |mask: u8| mask == 0 && already.is_empty();
    let maximal = (legal.into_iter())
        .filter(|&(mask, obeyed)| {
            Some(obeyed) >= best || (nobody_attacks(mask) && best_without_toll == 0)
        })
        .map(|(mask, _)| mask);
    Some(maximal.collect())
}

/// Something a creature may attack: what that costs, and the planeswalker it is if only so many more
/// creatures can attack it.
type Place<L> = (Price, Option<(<L as Layout>::Slot, u64)>);

/// What a creature owes to attack: the mana, and its Phyrexian symbols apart, which the mana
/// holds as plain ones and life may pay (see CR 107.4f).
type Price = (ManaCost, ManaCost);

/// The prices `a` and `b` together.
fn together(a: Price, b: Price) -> Option<Price> {
    Some((add_checked(a.0, b.0).ok()?, add_checked(a.1, b.1).ok()?))
}

/// The mana that the creature in `slot` owes for its counters by attacking `target`. `None` where a
/// cost can't be said.
fn counter_tax<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    target: AttackTarget<L>,
) -> Option<ManaCost> {
    let tax = tax_per_counter(s, t, slot, target).ok()?;
    Some(ManaCost::generic(u8::try_from(tax).ok()?))
}

/// What attacking costs, for the creatures of one declaration.
struct Prices {
    /// What one creature attacking each defending player costs: each player's cost applies only
    /// to the creatures attacking that player (see CR 802.3a).
    players: Vec<(Seat, Price)>,
    /// What the creatures attacking already owe for what each attacks.
    owed: Price,
}

impl Prices {
    /// The prices with the creatures of `already` attacking. `None` where a cost can't be said.
    fn of<L: Layout>(s: &State<L>, t: &GameTable, already: &[L::Slot]) -> Option<Prices> {
        let players: Vec<(Seat, Price)> = s
            .players_in_turn_order(s.defending_players())
            .map(|player| {
                let life = attack_life_symbols(s, t, player, false).ok()?;
                Some((player, (attack_cost(s, t, player).ok()?, life)))
            })
            .collect::<Option<_>>()?;
        let mut owed = (ManaCost::NONE, ManaCost::NONE);
        for &slot in already {
            if let Some(target) = s.object(slot).attack_target() {
                let life = attack_life_symbols_of(s, t, target).ok()?;
                owed = together(owed, (attack_cost_of(s, t, target).ok()?, life))?;
                let tax = counter_tax(s, t, slot, target)?;
                owed = together(owed, (tax, ManaCost::NONE))?;
            }
            let on = combat_cost_on(s, t, slot).ok()?;
            owed = together(owed, (on, ManaCost::NONE))?;
        }
        Some(Prices { players, owed })
    }

    /// Each different cost the creature in `slot` can owe by attacking something it may: only
    /// nothing if it may attack a planeswalker, a battle or a player for free. The players it
    /// can't attack, nor their planeswalkers, are left out (see CR 508.1c). A planeswalker that few
    /// creatures can attack is a place of its own. `None` where a cost can't be said.
    fn choices<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
    ) -> Option<Vec<Place<L>>> {
        let barred = combat::attackable::barred(s, t, slot);
        let may_attack =
            |player| s.defending_players().contains(player) && !barred.players.contains(player);
        let on = (combat_cost_on(s, t, slot).ok()?, ManaCost::NONE);
        let mut costs: Vec<Price> = Vec::new();
        let mut limited: Vec<Place<L>> = Vec::new();
        for (walker, d) in s.permanents_with_derived() {
            if d.types.contains(Types::BATTLE) {
                if combat::battles::attackable(s, walker)
                    && !(s.protector(walker))
                        .is_some_and(|player| barred.protectors.contains(player))
                {
                    costs.push(on);
                }
            } else if d.types.contains(Types::PLANESWALKER)
                && may_attack(d.controller)
                && !combat::cant_be_attacked(s, t, walker)
            {
                let place = AttackTarget::Planeswalker(walker);
                let life = attack_life_symbols_of(s, t, place).ok()?;
                let cost = together((attack_cost_of(s, t, place).ok()?, life), on)?;
                let tax = counter_tax(s, t, slot, place)?;
                let cost = together(cost, (tax, ManaCost::NONE))?;
                if let Some(room) = combat::room(s, t, walker) {
                    limited.push((cost, Some((walker, room))));
                } else if !costs.contains(&cost) {
                    costs.push(cost);
                }
            }
        }
        for &(player, cost) in
            (self.players.iter()).filter(|&&(p, _)| may_attack(p) && !barred.alone.contains(p))
        {
            let cost = together(cost, on)?;
            let tax = counter_tax(s, t, slot, AttackTarget::Player(player))?;
            let cost = together(cost, (tax, ManaCost::NONE))?;
            if !costs.contains(&cost) {
                costs.push(cost);
            }
        }
        Some(if costs.iter().any(|cost| cost.0.is_zero()) {
            vec![((ManaCost::NONE, ManaCost::NONE), None)]
        } else {
            (costs.into_iter().map(|cost| (cost, None)))
                .chain(limited)
                .collect()
        })
    }

    /// Every total the creatures attacking already and those added can owe, `added` holding the
    /// [`Prices::choices`] of each creature added and whether it is required to attack, with whether
    /// each of those attacks for free. `None` where a total can't be said.
    fn totals<'a, L: Layout>(
        &self,
        added: impl Iterator<Item = (&'a Vec<Place<L>>, bool)>,
    ) -> Option<Vec<(Price, bool)>> {
        // Each total with the planeswalkers of limited room attacked for it.
        let mut totals: Vec<(Price, bool, Vec<L::Slot>)> = vec![(self.owed, true, Vec::new())];
        for (choices, required) in added {
            let mut next = Vec::new();
            for (sum, free, taken) in &totals {
                for &(cost, limited) in choices {
                    let mut taken = taken.clone();
                    if let Some((walker, room)) = limited {
                        let there = taken.iter().filter(|&&other| other == walker).count();
                        if u64::try_from(there).ok()? >= room {
                            continue;
                        }
                        taken.push(walker);
                    }
                    let free = *free && (!required || cost.0.is_zero());
                    let more = (together(*sum, cost)?, free, taken);
                    if !next.contains(&more) {
                        next.push(more);
                    }
                }
            }
            totals = next;
        }
        Some(
            totals
                .into_iter()
                .map(|(sum, free, _)| (sum, free))
                .collect(),
        )
    }
}

/// Whether the active player can pay `total` to attack with `chosen`, those of which without
/// vigilance tap before it is paid and so can't tap for mana.
fn pays_to_attack<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    chosen: &[L::Slot],
    (total, life): Price,
) -> Option<bool> {
    let active = s.turn().active();
    let tapping: Bitboard<L::Slot> = chosen
        .iter()
        .copied()
        .filter(|&slot| !s.derived(slot).keywords.contains(Keywords::VIGILANCE))
        .collect();
    combat_payment(s, t, active, total, life, tapping)
}

/// Read the permission directly from the abilities, independently of the layers' rule index.
/// A life payment is chosen while the symbols still have their colors.
fn combat_payment<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    total: ManaCost,
    phyrexian: ManaCost,
    exclude: Bitboard<L::Slot>,
) -> Option<bool> {
    let any = s.battlefield().iter().any(|&slot| {
        let controller = s.controller(slot);
        s.abilities(t, slot).any(|(_, a)| {
            a.rule().is_some_and(|rule| {
                matches!(rule.what, vellum_card::Governed::SpendAsAnyColorForAnything)
                    && crate::filter::is_for(&rule.players, player, controller)
            })
        })
    });
    let mut known = true;
    let pays = |left: ManaCost, life| {
        let cost = if any { left.as_any_color() } else { left };
        let answer = reference_payment(
            s,
            t,
            player,
            cost,
            Paying::NOTHING.owing(life),
            exclude,
            &[],
        );
        known &= answer.is_some();
        Ok(answer.unwrap_or(false))
    };
    let paid = color_for_life::payable_phyrexian(s, t, player, total, phyrexian, pays).ok()?;
    (known || paid).then_some(paid)
}

/// Checks `combat::block_decision(s, t, chosen)` against exhaustive enumeration.
fn check_block_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    chosen: Option<L::Slot>,
) -> Result<(), Violation> {
    let Some(defender) = combat::blocking_player(s) else {
        return Ok(());
    };
    let Some(env) = BlockEnv::build(s, t, defender, chosen) else {
        return Ok(());
    };
    let Some(maximal) = env.maximal(s, t, defender, chosen) else {
        return Ok(());
    };

    let Ok(decision) = combat::block_decision(s, t, chosen) else {
        return Ok(());
    };

    if let Some(blocker) = chosen {
        let Candidates::Objects(offered) = decision.candidates else {
            return Ok(());
        };
        let Some(b_idx) = env.blockers.iter().position(|b| b.slot == blocker) else {
            return Ok(());
        };
        for (a_idx, atk) in env.attackers.iter().enumerate() {
            if !combat::can_block(s, t, blocker, atk.slot) || s.object(blocker).blocks(atk.slot) {
                continue;
            }
            let should_offer = maximal.iter().any(|ext| (ext[b_idx] & (1 << a_idx)) != 0);
            let is_offered =
                offered.any(|cand| cand == atk.slot || interchangeable(s, cand, atk.slot));
            check(
                is_offered == should_offer,
                "block target disagrees with enumerating reference",
                Some(At::Player(defender)),
            )?;
        }
    } else {
        let Candidates::Options(opts) = decision.candidates else {
            return Ok(());
        };
        let done_offered = opts.as_slice().contains(&Opt::Done);
        let done_legal = maximal.iter().any(|ext| ext.iter().all(|&m| m == 0));
        check(
            done_offered == done_legal,
            "block Opt::Done disagrees with enumerating reference",
            Some(At::Player(defender)),
        )?;
        let mut offered_slots = Vec::new();
        for &opt in opts.as_slice() {
            if let Opt::Block(slot) = opt {
                offered_slots.push(slot);
            }
        }
        for (b_idx, blk) in env.blockers.iter().enumerate() {
            if blk.options.len() <= 1 {
                continue;
            }
            let should_offer = maximal.iter().any(|ext| ext[b_idx] != 0);
            let is_offered = offered_slots
                .iter()
                .any(|&cand| cand == blk.slot || interchangeable(s, cand, blk.slot));
            check(
                is_offered == should_offer,
                "blocker candidate disagrees with enumerating reference",
                Some(At::Player(defender)),
            )?;
        }
    }
    Ok(())
}

/// `items` in order.
fn sorted<T: Ord>(mut items: Vec<T>) -> Vec<T> {
    vellum_kernel::sorting::sort(&mut items);
    items
}

/// Test helper: starting from the beginning of a `DeclareAttackers` or `DeclareBlockers` step,
/// verifies that every sequence of offered picks ends in a declaration the enumerating
/// reference calls legal and maximal, and that every such declaration (modulo `collapse`
/// equivalence) is reachable.
#[allow(clippy::too_many_lines)]
pub fn verify_all_paths<L: Layout>(s: &State<L>, t: &GameTable) {
    use std::collections::BTreeSet;

    let class_of = |slots: &[L::Slot]| -> Vec<usize> {
        let mut classes = Vec::with_capacity(slots.len());
        let mut reps: Vec<L::Slot> = Vec::new();
        for &slot in slots {
            if let Some(pos) = reps
                .iter()
                .position(|&r| r == slot || interchangeable(s, r, slot))
            {
                classes.push(pos);
            } else {
                classes.push(reps.len());
                reps.push(slot);
            }
        }
        classes
    };

    if let Pending::DeclareAttackers { attacker: None, .. } = *s.pending() {
        let active = s.turn().active();
        let restricted = rule_change::attacks_restricted(t);
        let eligible: Vec<L::Slot> = s
            .permanents_with_derived()
            .filter_map(|(slot, d)| {
                let o = s.object(slot);
                (d.controller == active
                    && d.types.contains(Types::CREATURE)
                    && !o.is_tapped()
                    && (!o.is_summoning_sick() || d.keywords.contains(Keywords::HASTE))
                    && !defender_stops(s, t, slot)
                    && !o.is_attacking()
                    && !(restricted && rule_change::cant_attack(s, t, slot)))
                .then_some(slot)
            })
            .collect();
        let classes = class_of(&eligible);
        let maximal =
            enumerate_attacks(s, t, &[], &eligible).expect("a cost and mana the reference says");
        let mut expected: BTreeSet<Vec<usize>> = BTreeSet::new();
        for mask in maximal {
            let mut decl: Vec<usize> = eligible
                .iter()
                .enumerate()
                .filter(|&(i, _)| (mask & (1 << i)) != 0)
                .map(|(i, _)| classes[i])
                .collect();
            vellum_kernel::sorting::sort(&mut decl);
            expected.insert(decl);
        }

        let mut reached: BTreeSet<Vec<usize>> = BTreeSet::new();
        let mut stack: Vec<State<L>> = vec![s.clone()];
        while let Some(cur) = stack.pop() {
            check_combat(&cur, t).expect("check_combat failed mid-attack");
            let dec = combat::attack_decision(&cur, t, None).expect("attack_decision");
            let Candidates::Options(opts) = dec.candidates else {
                panic!("expected Options");
            };
            assert!(
                !opts.as_slice().is_empty(),
                "attack decision offered no options (dead end)"
            );
            for &opt in opts.as_slice() {
                if opt == Opt::Done {
                    let mut decl: Vec<usize> = eligible
                        .iter()
                        .enumerate()
                        .filter(|&(_, &slot)| cur.object(slot).is_attacking())
                        .map(|(i, _)| classes[i])
                        .collect();
                    vellum_kernel::sorting::sort(&mut decl);
                    assert!(
                        expected.contains(&decl),
                        "reached illegal or non-maximal attack declaration: {decl:?}, expected one of {expected:?}"
                    );
                    reached.insert(decl);
                } else if let Opt::Attack { slot, band: None } = opt {
                    let mut next = cur.clone();
                    let mut sink = crate::replacement::event::Sink::default();
                    combat::attack(&mut next, t, &mut sink, opt).expect("apply attack");
                    // Aims the attacker at the last target offered: a planeswalker if the
                    // defending player controls one, which never costs more to attack. Where some
                    // creature must attack a player, or owes for its counters, what the others may
                    // do depends on what this one attacks, so every target is tried.
                    if let Pending::DeclareAttackers {
                        attacker: Some(aiming),
                        ..
                    } = *next.pending()
                    {
                        let aim = combat::attack_decision(&next, t, Some(aiming)).expect("aim");
                        // A band attacks one of the same targets, so only those are tried.
                        let targets: Vec<Opt<L>> = (aim.candidates.options())
                            .filter(|target| !matches!(target, Opt::Attack { .. }))
                            .collect();
                        let last = targets.len().checked_sub(1).expect("a target");
                        let each = tax_per_counter_possible(t)
                            || !(t.rules_of(RuleKind::MustAttackYouOrPlaneswalkers)).is_empty();
                        for &target in &targets[if each { 0 } else { last }..] {
                            let mut aimed = next.clone();
                            combat::attack(&mut aimed, t, &mut sink, target)
                                .expect("apply defender");
                            stack.push(aimed);
                        }
                    } else {
                        stack.push(next);
                    }
                    let _ = slot;
                }
            }
        }
        assert_eq!(
            reached, expected,
            "reachable attack declarations differ from enumerating reference"
        );
    } else if let Pending::DeclareBlockers { blocker: None, .. } = *s.pending() {
        let defender = combat::blocking_player(s).expect("defender");
        let env = BlockEnv::build(s, t, defender, None).expect("board within reference limit");
        let maximal = (env.maximal(s, t, defender, None)).expect("within enumeration cap");
        let b_slots: Vec<L::Slot> = env.blockers.iter().map(|b| b.slot).collect();
        let a_slots: Vec<L::Slot> = env.attackers.iter().map(|a| a.slot).collect();
        let b_classes = class_of(&b_slots);
        let a_classes = class_of(&a_slots);

        let mut expected: BTreeSet<Vec<(usize, usize)>> = BTreeSet::new();
        for ext in maximal {
            let mut pairs = Vec::new();
            for (b_i, &mask) in ext.iter().enumerate() {
                for (a_i, &a_class) in a_classes.iter().enumerate() {
                    // A forced block may be declared already, and the reference adds to it.
                    if (mask & (1 << a_i)) != 0 || s.object(b_slots[b_i]).blocks(a_slots[a_i]) {
                        pairs.push((b_classes[b_i], a_class));
                    }
                }
            }
            vellum_kernel::sorting::sort(&mut pairs);
            expected.insert(pairs);
        }

        let mut reached: BTreeSet<Vec<(usize, usize)>> = BTreeSet::new();
        let mut stack: Vec<State<L>> = vec![s.clone()];
        let mut visited = BTreeSet::new();
        while let Some(cur) = stack.pop() {
            check_combat(&cur, t).expect("check_combat failed mid-block");
            let dec = combat::block_decision(&cur, t, None).expect("block_decision");
            let Candidates::Options(opts) = dec.candidates else {
                panic!("expected Options");
            };
            assert!(
                !opts.as_slice().is_empty(),
                "block decision offered no options (dead end)"
            );
            for &opt in opts.as_slice() {
                if opt == Opt::Done {
                    let mut pairs = Vec::new();
                    for (b_i, &b_slot) in b_slots.iter().enumerate() {
                        for (a_i, &a_slot) in a_slots.iter().enumerate() {
                            if cur.object(b_slot).blocks(a_slot) {
                                pairs.push((b_classes[b_i], a_classes[a_i]));
                            }
                        }
                    }
                    vellum_kernel::sorting::sort(&mut pairs);
                    assert!(
                        expected.contains(&pairs),
                        "reached illegal or non-maximal block declaration: {pairs:?}, expected one of {expected:?}"
                    );
                    reached.insert(pairs);
                } else if let Opt::Block(b_slot) = opt {
                    let mut picked = cur.clone();
                    let mut sink = crate::replacement::event::Sink::default();
                    combat::choose_blocker(&mut picked, t, &mut sink, opt).expect("choose blocker");
                    check_combat(&picked, t).expect("check_combat failed at block target");
                    let target_dec = combat::block_decision(&picked, t, Some(b_slot))
                        .expect("block target decision");
                    let Candidates::Objects(targets) = target_dec.candidates else {
                        panic!("expected Objects");
                    };
                    assert!(
                        !targets.is_empty(),
                        "chosen blocker offered no targets (dead end)"
                    );
                    for &a_slot in picked.battlefield() {
                        if !targets.contains(a_slot) {
                            continue;
                        }
                        let mut next = picked.clone();
                        combat::block_attacker(&mut next, t, &mut sink, a_slot)
                            .expect("block attacker");
                        // One creature that blocks two attackers is not two that block one
                        // each: what each blocker blocks, and what blocks each attacker.
                        let (mut blocks, mut blocked) = (Vec::new(), Vec::new());
                        for (&bs, &class) in b_slots.iter().zip(&b_classes) {
                            let of_attackers = a_slots.iter().zip(&a_classes);
                            let row = of_attackers.filter(|&(&a, _)| next.object(bs).blocks(a));
                            blocks.push((class, sorted(row.map(|(_, &class)| class).collect())));
                        }
                        for (&a, &class) in a_slots.iter().zip(&a_classes) {
                            let of_blockers = b_slots.iter().zip(&b_classes);
                            let row = of_blockers.filter(|&(&bs, _)| next.object(bs).blocks(a));
                            blocked.push((class, sorted(row.map(|(_, &class)| class).collect())));
                        }
                        let key = (sorted(blocks), sorted(blocked));
                        if visited.insert(key) {
                            stack.push(next);
                        }
                    }
                }
            }
        }
        assert_eq!(
            reached, expected,
            "reachable block declarations differ from enumerating reference"
        );
    } else {
        panic!("verify_all_paths expects DeclareAttackers or DeclareBlockers");
    }
}
