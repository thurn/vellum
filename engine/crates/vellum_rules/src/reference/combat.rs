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
//! Where teams share their turns (see CR 805.10b), the declarations are those of the whole team. The
//! player whose part is under way is offered the creatures of theirs that some legal one has, and may
//! finish if some legal one has no more of theirs. None of them may have a creature that a teammate
//! who finished left home.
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
use crate::casting::color_for_life;
use crate::combat;
use crate::continuous::combat_rules::{
    attacks_for_free, combat_rules_for, combat_rules_on, defender_stops, partners_needed,
    sickness_stops,
};
use crate::continuous::rule_change::{self, SpendsToActivate};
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

mod block_paths;
mod blocking;
mod brought;
mod crowded;
mod hosts;
mod parts;
mod paths;
mod prices;
mod requirements;
use blocking::{BlockEnv, RefBlocker, Turn};
use brought::{Declarations, Declared};
pub use paths::verify_all_paths;
use prices::{Place, Price, Prices};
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
    let active = combat::attacking_player(s);
    let mut already = Vec::new();
    let mut eligible = Vec::new();
    let restricted = rule_change::attacks_restricted(t);
    for (slot, d) in s.permanents_with_derived() {
        if !s.is_active(d.controller) || !d.types.contains(Types::CREATURE) {
            continue;
        }
        let o = s.object(slot);
        if o.is_attacking() {
            already.push(slot);
        } else if !o.is_tapped()
            && !sickness_stops(s, t, slot, d.keywords)
            && !defender_stops(s, t, slot)
            && (!restricted || !rule_change::cant_attack(s, t, slot))
        {
            eligible.push(slot);
        }
    }
    if already.len() + eligible.len() > MAX_CREATURES_PER_SIDE {
        return Ok(());
    }

    let Some(mut maximal) = enumerate_attacks(s, t, &already, &eligible) else {
        return Ok(());
    };
    let of = |is_one: &dyn Fn(Seat) -> bool| {
        (eligible.iter().enumerate())
            .filter(|&(_, &slot)| is_one(s.controller(slot)))
            .fold(0u8, |mask, (at, _)| mask | 1 << at)
    };
    let finished = combat::shared_attack::done(s);
    let (theirs, gone) = (of(&|by| by == active), of(&|by| finished.contains(by)));
    maximal.retain(|mask| mask & gone == 0);
    let Ok(decision) = combat::attack_decision(s, t, None) else {
        return Ok(());
    };
    let Candidates::Options(opts) = decision.candidates else {
        return Ok(());
    };

    let done_offered = opts.as_slice().contains(&Opt::Done);
    let done_legal = maximal.iter().any(|mask| mask & theirs == 0);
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
        let should_offer = maximal.iter().any(|mask| (mask & theirs & (1 << i)) != 0);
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
        .filter(|&p| !barred.contains(p) && combat::player_room(s, t, p) != Some(0))
        .filter(|&p| attacks_for_free(s, t, slot, AttackTarget::Player(p)).is_ok_and(|free| free))
        .map(|p| {
            goaders.without(p).count()
                + u32::try_from(aimed_requirements(s, t, slot, p))
                    .expect("fewer effects than fit in u32")
                + crate::combat::attacks_player::of_hosts(s, t, slot, Some(p))
                + requirements::of_controllers_effects(s, t, slot, p)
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
                && !barred.bars_planeswalker(d.controller)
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
/// obeying the maximum possible number of requirements ([`brought::maximal`]). `None` where the cost
/// or the mana can't be said.
fn enumerate_attacks<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    already: &[L::Slot],
    eligible: &[L::Slot],
) -> Option<Vec<u8>> {
    let brings = |slot: &L::Slot| requirements::brings_every_creature(s, t, *slot);
    let declared: usize = already.iter().map(brings).sum();
    let brought: Vec<usize> = eligible.iter().map(brings).collect();
    // Creatures that must all attack once one of them does. Which of these requirements there are
    // depends on the declaration, so each choice of them is measured by itself.
    let together = requirements::together(s, t);
    let start = if !already.is_empty() && !together.is_empty() {
        Some(crowded::BeforeAttackers::of(s, t, already, eligible)?)
    } else {
        None
    };
    let mut maximal = Vec::new();
    for asked in 0..1usize << together.len() {
        let asked: Vec<bool> = (0..together.len())
            .map(|at| asked & (1 << at) != 0)
            .collect();
        maximal.extend(brought::maximal(
            already.is_empty(),
            declared,
            &brought,
            &|raised| {
                declarations(
                    s,
                    t,
                    already,
                    eligible,
                    raised,
                    (&together, &asked),
                    start.as_ref(),
                )
            },
        )?);
    }
    maximal.sort_unstable();
    Some(maximal)
}

/// The most creatures that can attack: a limit on any player of a team that attacks together is one on
/// its attack.
fn attack_limit<L: Layout>(s: &State<L>, t: &GameTable) -> usize {
    let of_kind = t.rules_of(RuleKind::CombatLimit);
    (s.active_players().in_seat_order())
        .flat_map(|player| combat_rules_for(s, t, player).common(of_kind).iter())
        .filter_map(|id| {
            if let Governed::CombatLimit { attackers, .. } = t.rule(id).what {
                attackers.map(usize::from)
            } else {
                None
            }
        })
        .min()
        .unwrap_or(u8::MAX.into())
}

/// The creatures of `chosen` that `player` pays for.
fn of_player<L: Layout>(s: &State<L>, chosen: &[L::Slot], player: Seat) -> Vec<L::Slot> {
    (chosen.iter().copied())
        .filter(|&slot| parts::payer(s, slot) == player)
        .collect()
}

/// Whether some of `totals`, the ways for `chosen` to attack, can be paid by each player for their own
/// creatures, and whether one can where each creature that is required to attack does so for free.
/// `affordable` says whether a player has not refused to pay an amount.
fn can_pay_some<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    totals: &[(prices::Owed, bool)],
    chosen: &[L::Slot],
    affordable: &dyn Fn(Seat, u32) -> bool,
) -> Option<(bool, bool)> {
    let (mut paid, mut required_free) = (false, false);
    for (owed, free) in totals {
        if paid && (!free || required_free) {
            continue;
        }
        let mut each = true;
        for &(player, total) in owed {
            each = each
                && (prices::is_free(&total)
                    || affordable(player, total.0.mana_value().max(total.1.generic).into())
                        && pays_to_attack(s, t, player, &of_player(s, chosen, player), total)?);
        }
        if each {
            paid = true;
            required_free |= *free;
        }
    }
    Some((paid, required_free))
}

/// The subsets of `eligible` (as bitmasks) that can be declared beside `already`, each with the
/// requirements it obeys, where the creatures that bring every other one along make `raised`
/// requirements of each creature, and those of `together` that `asked` picks make one of each of
/// their own. A declaration whose cost to attack
/// can't be paid is illegal: creatures added attack a planeswalker, a battle or a player for
/// free if they can, and otherwise whichever defending players make the total payable; the
/// creatures attacking already pay for the player each attacks; and the attackers without
/// vigilance can't tap for mana to pay. `None` where the cost or the mana can't be said.
fn declarations<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    already: &[L::Slot],
    eligible: &[L::Slot],
    raised: usize,
    (together, asked): (&[requirements::Together<L>], &[bool]),
    start: Option<&crowded::BeforeAttackers<L>>,
) -> Option<Declarations> {
    let limit = attack_limit(s, t);
    // The player who declares now refused to pay for more.
    let most_paid = if let Pending::DeclareAttackers { most, .. } = *s.pending() {
        most
    } else {
        u8::MAX
    };
    let declaring = combat::attacking_player(s);
    let affordable = |player: Seat, n: u32| {
        player != declaring || most_paid == u8::MAX || n <= u32::from(most_paid)
    };
    let of_player = |chosen: &[L::Slot], player| of_player(s, chosen, player);

    let prices = Prices::of(s, t, already)?;
    let choices: Vec<Vec<Place<L>>> = (eligible.iter())
        .map(|&slot| prices.choices(s, t, slot))
        .collect::<Option<_>>()?;
    // How many others must attack beside a creature, by each rule that says so.
    let others_needed = |slot: L::Slot| requirements::others_needed(s, t, slot, true);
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
    // Requirements that count only once some creature attacks.
    let toll = |slot| raised + requirements::once_any_attacks(s, t, slot);
    let crowded = crowded::counts(s, t, eligible, &|slot| {
        needs_greater(slot) || !partners_needed(s, t, slot, true).is_empty()
    });
    let more = |slot: L::Slot| {
        (together.iter().zip(asked))
            .filter(|&(group, &asked)| asked && group.creatures.contains(&slot))
            .count()
    };
    // Whether the finished declaration sets off just the requirements that `asked` picks.
    let sets_off_asked = |chosen: &[L::Slot]| {
        (together.iter().zip(asked))
            .all(|(group, &asked)| asked == chosen.iter().any(|slot| group.causes.contains(slot)))
    };
    // A creature that owes a cost wherever it may attack is not required to (see CR 508.1d).
    let reqs = |slot: L::Slot| -> usize {
        let free = |places: Vec<Place<L>>| places.iter().any(|(cost, _)| prices::is_free(cost));
        if parts::owes(s, t, slot) || !prices.choices(s, t, slot).is_some_and(free) {
            return 0;
        }
        creature_requirements(s, t, slot, RuleKind::MustAttack)
            + toll(slot)
            + more(slot)
            + goad_requirements(s, t, slot, s.defending_players(), s.defending_players())
    };

    // Whether the creatures of `mask` can be paid for to attack something, and whether they can with
    // each that is required to attack doing so for free.
    let paid_for = |mask: usize, chosen: &[L::Slot]| -> Option<(bool, bool)> {
        let added = (choices.iter().enumerate())
            .filter(|&(i, _)| (mask & (1 << i)) != 0)
            .map(|(i, places)| {
                let slot = eligible[i];
                (places, reqs(slot) > 0, parts::payer(s, slot))
            });
        can_pay_some(s, t, &prices.totals::<L>(added)?, chosen, &affordable)
    };

    // The most requirements a declaration can obey with no creature required to pay (see
    // CR 508.1d), and each declaration that can be paid for with how many it obeys.
    let one_attacker: Vec<Seat> = (s.active_players().in_seat_order())
        .filter(|&player| requirements::one_attacker_demanded(s, t, player))
        .collect();
    let mut best_without_toll = 0;
    let mut payable = Vec::new();
    for mask in 0..1usize << eligible.len() {
        let mut chosen: Vec<L::Slot> = already.to_vec();
        for (i, &slot) in eligible.iter().enumerate() {
            if (mask & (1 << i)) != 0 {
                chosen.push(slot);
            }
        }
        if chosen.len() > limit {
            continue;
        }
        if (chosen.iter()).any(|&slot| others_needed(slot) > chosen.len() - 1) {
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
        let alone = |at| requirements::partners_among(s, t, &chosen, at, true).contains(&0);
        if (0..chosen.len()).any(alone) {
            continue;
        }
        if chosen.len() > 1 && chosen.iter().any(|&slot| is_solitary(slot)) {
            continue;
        }
        let (paid, required_free) = paid_for(mask, &chosen)?;
        let parts_paid = |player| {
            let theirs = of_player(&chosen, player);
            affordable(player, parts::owed(s, t, player, &theirs))
                && parts::payable(s, t, player, &theirs)
        };
        if !paid || !s.active_players().in_seat_order().all(parts_paid) {
            continue;
        }
        // No creature that owes a cost has to attack for another's requirement either.
        let required_free =
            required_free && !(chosen[already.len()..].iter()).any(|&c| parts::owes(s, t, c));
        let of_each: Vec<usize> = chosen.iter().map(|&c| reqs(c)).collect();
        let added = &chosen[already.len()..];
        let counted = crowded::or_hosts(s, t, crowded, (already, added), &of_each, &|c| {
            raised + more(c)
        });
        let Some(obeyed) = counted else { continue };
        // Any attacker obeys the requirement to attack with one, but nobody has to pay for that.
        let some_attacker = (one_attacker.iter())
            .filter(|&&player| !of_player(&chosen, player).is_empty())
            .count();
        let unpaid = some_attacker == 0
            || !(added.iter()).any(|&slot| parts::owes(s, t, slot))
                && crowded::fits_unpaid(s, t, added);
        let asks = obeyed + if unpaid { some_attacker } else { 0 };
        let measured = required_free || crowded;
        payable.push(Declared {
            mask: u8::try_from(mask).expect("at most 6 creatures"),
            obeyed: obeyed + some_attacker,
            asks: measured.then_some(asks),
            as_asked: sets_off_asked(&chosen),
        });
        if measured {
            // Every creature required at all has these requirements, which no attack at all obeys.
            let tolls: usize = (chosen.iter().zip(&of_each))
                .filter(|&(_, &of)| of > 0)
                .map(|(&slot, _)| toll(slot))
                .sum();
            best_without_toll = best_without_toll.max(asks - tolls);
        }
    }
    let initial = if let Some(start) = start {
        Some(
            declarations(
                &start.state,
                t,
                &[],
                &start.eligible,
                raised,
                (together, asked),
                None,
            )?
            .payable,
        )
    } else {
        None
    };
    Some(Declarations {
        payable,
        best_without_toll,
        initial,
    })
}

/// Whether `player` can pay `total` to attack with `chosen`, their creatures, those of which without
/// vigilance tap before it is paid and so can't tap for mana, nor can a creature tapped for a cost.
fn pays_to_attack<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    chosen: &[L::Slot],
    (total, life): Price,
) -> Option<bool> {
    let tapping: Bitboard<L::Slot> = chosen
        .iter()
        .copied()
        .filter(|&slot| !s.derived(slot).keywords.contains(Keywords::VIGILANCE))
        .collect();
    parts::payable_with(s, t, (player, false), chosen, &mut |tapped| {
        combat_payment(s, t, player, total, life, tapping | tapped)
    })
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
    let says = |slot| {
        let controller = s.controller(slot);
        (s.abilities(t, slot).filter_map(|(_, a)| a.rule()))
            // Only the rules about spending mana are asked who they are for: the players of
            // another rule may be ones that only a resolution can name.
            .filter_map(|rule| {
                let spends = if let Governed::SpendOnlyAs { color } = rule.what {
                    SpendsToActivate::OnlyAs(color)
                } else if let Governed::SpendColorAsColor { from, to } = rule.what {
                    SpendsToActivate::one_as(from, to)
                } else if matches!(rule.what, Governed::SpendAsAnyColorForAnything) {
                    SpendsToActivate::AnyColor
                } else {
                    return None;
                };
                s.is_for(&rule.players, player, controller)
                    .then_some(spends)
            })
            .fold(SpendsToActivate::AsPrinted, SpendsToActivate::and)
    };
    let spends = (s.battlefield().iter())
        .map(|&slot| says(slot))
        .fold(super::started_spending(s, t, player), SpendsToActivate::and);
    // What the cost asks for in life comes beside any symbol that life pays.
    let outright = phyrexian.generic;
    if !combat::attack_cost::can_pay_outright(s, t, player, outright.into()) {
        return Some(false);
    }
    let mut known = true;
    let pays = |left: ManaCost, life: u16| {
        let cost = spends.matched(left);
        let answer = reference_payment(
            s,
            t,
            player,
            cost,
            Paying::NOTHING.owing(life.saturating_add(outright.into())),
            exclude,
            &[],
        );
        known &= answer.is_some();
        Ok(answer.unwrap_or(false))
    };
    let paid =
        color_for_life::payable_phyrexian(s, t, player, total, phyrexian, outright.into(), pays)
            .ok()?;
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
        // The teammates who declare after this player may still add what makes it legal.
        let adds = |(b, &added): (&RefBlocker<L>, &u8)| b.turn == Turn::Now && added != 0;
        let done_legal = maximal
            .iter()
            .any(|ext| !env.blockers.iter().zip(ext).any(adds));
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
            if blk.options.len() <= 1 || blk.turn != Turn::Now {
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
