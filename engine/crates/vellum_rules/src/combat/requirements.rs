//! Attack and block requirements and restrictions ([CR 508.1c], [CR 508.1d], [CR 509.1b],
//! [CR 509.1c], [CR 702.111b]): finds the most requirements any legal completion of the current
//! partial declaration can obey, and filters offered picks to those that can still reach it.
//!
//! Every function here is out of line (`#[cold]` / `#[inline(never)]`) and called only when
//! [`Capability::CombatRequirements`] is set, so games without combat requirements or menace
//! pay one capability test.
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//! [CR 702.111b]: https://yawgatog.com/resources/magic-rules/#R702111b
//!
//! Implements: CR 702.111b

use super::attack_cost::{self, AttackCosts, AttackSource};
use super::unattackable::limits_possible;
use super::{
    attack_parts, attackable, attacks_others, attacks_permanent, attacks_player, block_cost,
};
use super::{banding, can_block, eligible_attackers, eligible_blockers_with};
use crate::actions::goad;
use crate::bitboard::Bitboard;
use crate::continuous::combat_rules::{
    combat_cost_on, combat_requirement_count, combat_rules_for, combat_rules_on,
};
use crate::continuous::rule_change::groups;
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::engine::{collapse, interchangeable};
use crate::fixed::Full;
use crate::ids::{Seat, SlotId};
use crate::layout::{Layout, Queue};
use crate::state::{AttackTarget, RuleKind, State};
use crate::table::{Capability, GameTable};
use vellum_card::Governed;
use vellum_kernel::Number as _;
use vellum_kernel::stacks::TokenMultiplicity as _;

mod attack_scores;
mod blocks;
mod hosts;
mod places;
mod solitary;

pub(super) use attack_scores::needs_greater_power_to_attack;
use attack_scores::{Chosen, attack_greater_power_unmet, best_of, needs_greater_power_to_block};
use blocks::BlockBoard;
pub(super) use hosts::keep_targets;
use hosts::{Hosts, Joining};
use places::free_places;
pub(super) use places::leaves_a_requirement;
use solitary::Solitary;
pub(super) use solitary::may_join;
pub use solitary::only_attacks_alone;

/// Populates the legal attacker picks (including `Opt::Done` and banding options) when
/// [`Capability::CombatRequirements`] is set ([CR 508.1c], [CR 508.1d]).
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
/// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
#[cold]
#[inline(never)]
#[allow(
    clippy::too_many_lines,
    reason = "The fast path, requirements search and banding picks share the declaration inputs."
)]
pub(super) fn attack_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    list: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let attackers = collapse(s, eligible_attackers::<L, false>(s, t).collect());
    let limit = attack_limit(s, t, s.turn().active());
    let declared = attack_cost::attacking(s);
    let has_alone = !t.rules_of(RuleKind::Alone).is_empty();
    let count = usize::try_from(s.count_objects(declared)).unwrap_or(usize::MAX);
    // With no room for another attacker, the requirements already obeyed are maximal.
    if !has_alone && (count >= limit || attackers.is_empty()) {
        if count <= limit {
            list.push(Opt::Done)?;
        }
        return Ok(());
    }
    let costs = AttackCosts::of(s, t)?;
    let costs = costs.as_ref();
    // The creatures that owe a cost wherever they may attack, though another could attack for
    // free or for less: each is offered while a target of its own can be paid for.
    let mut always_pay = Bitboard::EMPTY;
    if costs.is_some() {
        for slot in eligible_attackers::<L, false>(s, t) {
            if may_join(s, t, declared, slot) && attackable::always_pays(s, t, slot)? {
                always_pay.insert(slot);
            }
        }
    }
    let waived = costs.is_some_and(AttackCosts::waives);
    // The players some creature must still attack, which is a requirement of no one creature.
    let unmet = if waived {
        Vec::new()
    } else {
        hosts::unmet(s, t, declared)
    };
    let has_requirement = !waived
        && (!unmet.is_empty()
            || !(t.rules_of(RuleKind::MustAttack))
                .union(t.rules_of(RuleKind::Goaded))
                .union(t.rules_of(RuleKind::AttacksOthers))
                .union(t.rules_of(RuleKind::AttacksPermanent))
                .union(t.rules_of(RuleKind::AttacksHostsController))
                .is_empty());
    let mut joining = None;

    // With neither an individual requirement nor a restriction on attacking alone,
    // only the player limit and the cost to attack can rule out a pick.
    let (done, kept) = if !has_alone && !has_requirement {
        let mut kept = Bitboard::EMPTY;
        if count < limit {
            match costs {
                None => kept = attackers,
                Some(costs) => {
                    let paying = attack_cost::attacking_at_a_cost(s, t, declared)
                        + u64::from(costs.new_attackers_pay());
                    for &slot in s
                        .battlefield()
                        .iter()
                        .filter(|&&slot| attackers.contains(slot))
                    {
                        let mut with_pick = declared;
                        if !L::Multiplicity::SUPPORTED || s.multiplicity(slot) == 1 {
                            with_pick.insert(slot);
                        }
                        let payable = if always_pay.contains(slot) {
                            attackable::payable(s, t, slot)?
                        } else {
                            costs.pays(s, t, paying, with_pick)?
                        };
                        if payable {
                            kept.insert(slot);
                        }
                    }
                }
            }
        }
        (count <= limit, kept)
    } else {
        let rules = |slot| AttackPick::of(s, t, slot, has_requirement);
        let mut chosen = Chosen::default();
        for &slot in s
            .battlefield()
            .iter()
            .filter(|&&slot| declared.contains(slot))
        {
            let pick = rules(slot)?;
            chosen = chosen.with(pick.required, pick.alone, pick.power, pick.needs_greater);
        }
        let free = if costs.is_some() && limits_possible(t) {
            free_places(s, t)?
        } else {
            None
        };
        let mut board = AttackBoard {
            declared,
            free,
            chosen,
            limit,
            paying: costs.map_or(0, |_| attack_cost::attacking_at_a_cost(s, t, declared)),
            eligible: eligible_attackers::<L, false>(s, t)
                .filter(|&slot| !always_pay.contains(slot) && may_join(s, t, declared, slot))
                .map(rules)
                .collect::<Result<_, _>>()?,
        };
        let solitary = Solitary::split_from(&mut board, s, t, &unmet, costs)?;
        let hosts = Hosts::of(s, t, unmet, &mut board.eligible, costs)?;
        let goal = (hosts.best(&board, s, t, None, costs)?)
            .max(solitary.best(s, t, None, costs)?)
            .unwrap_or(0);
        let done = chosen.count <= limit
            && !(chosen.count == 1 && chosen.sole_alone)
            && !chosen.needs_greater_unmet()
            && chosen.obeyed >= goal;
        let paid_company = always_pay.any(|slot| !only_attacks_alone(s, t, slot));
        let allows = |pick: AttackPick<L::Slot>| {
            if only_attacks_alone(s, t, pick.slot) {
                let best = solitary.best(s, t, Some(pick), costs)?;
                return Ok(best.is_some_and(|n| n >= goal));
            }
            match hosts.best(&board, s, t, Some(pick), costs)? {
                Some(n) => Ok(n >= goal),
                // The completions counted add only creatures that can attack for free. One that owes a
                // cost is company too for a creature that can't attack alone or needs greater power.
                None if pick.alone
                    && !pick.needs_greater
                    && chosen.count == 0
                    && limit > 1
                    && goal == 0 =>
                {
                    Ok(paid_company && attackable::payable(s, t, pick.slot)?)
                }
                None if pick.needs_greater && chosen.count == 0 && limit > 1 && goal == 0 => {
                    let has_bigger = always_pay.any(|slot| {
                        !only_attacks_alone(s, t, slot)
                            && !needs_greater_power_to_attack(s, t, slot)
                            && s.power(t, slot).to_i64() > pick.power
                    });
                    Ok(has_bigger && attackable::payable(s, t, pick.slot)?)
                }
                None => Ok::<_, Full>(false),
            }
        };
        let mut kept = Bitboard::EMPTY;
        for &pick in board.eligible.iter().chain(solitary.eligible()) {
            if attackers.contains(pick.slot) && allows(pick)? {
                kept.insert(pick.slot);
            }
        }
        for slot in s.battlefield().iter().copied() {
            if always_pay.contains(slot)
                && attackers.contains(slot)
                && attackable::payable(s, t, slot)?
                && allows(rules(slot)?)?
            {
                kept.insert(slot);
            }
        }
        if !hosts.is_empty() || !t.rules_of(RuleKind::AttacksPermanent).is_empty() {
            joining = Some(Joining { hosts, board, goal });
        }
        (done, kept)
    };
    let (done, kept) = if costs.is_some() && limits_possible(t) {
        // A creature counted as attacking a planeswalker for free may find no room there.
        let mut payable = Bitboard::EMPTY;
        for slot in s.battlefield().iter().copied() {
            if kept.contains(slot) && attackable::payable(s, t, slot)? {
                payable.insert(slot);
            }
        }
        // With no attack left to pay for, what is declared obeys as many requirements as it can.
        let alone = count == 1 && declared.any(|slot| cant_attack_alone(s, t, slot));
        let greater_unmet = has_alone && attack_greater_power_unmet(s, t, declared);
        (
            done || (payable.is_empty() && count <= limit && !alone && !greater_unmet),
            payable,
        )
    } else {
        (done, kept)
    };
    if done {
        list.push(Opt::Done)?;
    }
    Candidates::<L>::extend_options(list, kept, |out, slot| {
        out.push(Opt::attack(slot))?;
        if L::Multiplicity::SUPPORTED && !has_alone && !has_requirement {
            let mult = s.multiplicity(slot);
            // A stack may be too many for the one planeswalker that is free to attack.
            if mult > 1
                && !attack_parts::owes(s, t, slot)
                && combat_cost_on(s, t, slot)?.is_zero()
                && !(costs.is_some() && limits_possible(t))
                && count.saturating_add(usize::try_from(mult).unwrap_or(usize::MAX)) <= limit
            {
                let payable = match costs {
                    None => true,
                    // Priced already as the whole stack.
                    Some(_) if always_pay.contains(slot) => true,
                    Some(costs) => {
                        let extra = if costs.new_attackers_pay() { mult } else { 0 };
                        let paying =
                            attack_cost::attacking_at_a_cost(s, t, declared).saturating_add(extra);
                        let mut with_all = declared;
                        with_all.insert(slot);
                        costs.pays(s, t, paying, with_all)?
                    }
                };
                if payable {
                    out.push(Opt::AttackAll(slot))?;
                }
            }
        }
        Ok(())
    })?;
    if t.can(Capability::Banding) {
        banding::append_attack_options(s, t, kept, list, |slot, first| {
            if !attackable::may_join(s, t, slot, first) {
                return Ok(false);
            }
            // The creature attacks what the band does, which may leave a player unattacked.
            if let Some(joining) = &joining
                && !joining.allows(s, t, slot, first, costs)?
            {
                return Ok(false);
            }
            // Targets of different costs: the creature was offered at the cheapest one's.
            if costs.is_some_and(AttackCosts::differ) {
                return attack_cost::pays_to_join(s, t, slot, first);
            }
            let Some(costs) = costs.filter(|costs| !costs.new_attackers_pay()) else {
                return Ok(true);
            };
            // Joining a band fixes the creature's target (see CR 702.22d: "All creatures in
            // an attacking band must attack the same player, planeswalker, or battle."),
            // skipping the target decision that checks the cost of attacking the player.
            if !matches!(
                s.object(first).attack_target(),
                Some(AttackTarget::Player(_))
            ) {
                return Ok(true);
            }
            let mut attackers = declared;
            attackers.insert(slot);
            costs.pays(
                s,
                t,
                attack_cost::attacking_at_a_cost(s, t, declared) + 1,
                attackers,
            )
        })?;
    }
    Ok(())
}

/// Populates the legal blocker picks (`Opt::Done` and `Opt::Block`) when
/// [`Capability::CombatRequirements`] is set ([CR 509.1b], [CR 509.1c]).
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
#[cold]
#[inline(never)]
pub(super) fn block_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    list: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let board = BlockBoard::of(s, t, player);
    let able = collapse(s, blockers_against(s, t, player, board.attackers).collect());
    let (done, kept) = board.options(s, t, able)?;
    if done {
        list.push(Opt::Done)?;
    }
    Candidates::<L>::extend_options(list, kept, |out, slot| out.push(Opt::Block(slot)))
}

/// Filters the attackers `blocker` can block to those that lead to a legal completion obeying
/// the most requirements ([CR 509.1b], [CR 509.1c]).
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
#[cold]
#[inline(never)]
pub(super) fn block_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    blocker: L::Slot,
) -> Result<Bitboard<L::Slot>, Full> {
    let board = BlockBoard::of(s, t, s.controller(blocker));
    let attackers = collapse(s, board.legal_targets(s, t, blocker));
    board.targets(s, t, blocker, attackers)
}

/// Checks whether to open `player`'s block declaration using the same ordinary eligibility
/// check as the declaration without walking the whole battlefield for each defender. A player
/// who can't pay for even one creature to block is not asked.
#[cold]
pub(super) fn can_declare_blockers<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    let attackers = s
        .battlefield()
        .iter()
        .copied()
        .filter(|&slot| is_blockable(s.object(slot).attack_target()))
        .collect();
    block_cost::most(s, t, player) > 0
        && blockers_against(s, t, player, attackers)
            .any(|slot| block_cost::pays_for_its_own(s, t, player, slot))
}

fn is_blockable<L: Layout>(target: Option<AttackTarget<L>>) -> bool {
    matches!(
        target,
        Some(AttackTarget::Player(_) | AttackTarget::Planeswalker(_) | AttackTarget::Battle(_))
    )
}

fn blockers_against<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
    attackers: Bitboard<L::Slot>,
) -> impl Iterator<Item = L::Slot> + 'a {
    eligible_blockers_with(s, t, player, move |blocker, already_blocking| {
        attackers.any(|attacker| {
            (!already_blocking || !s.object(blocker).blocks(attacker))
                && can_block(s, t, blocker, attacker)
        })
    })
}

/// The maximum number of attackers `player` may declare this combat ([CR 508.1c]).
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
#[cold]
#[inline(never)]
fn attack_limit<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> usize {
    let rules = combat_rules_for(s, t, player).common(t.rules_of(RuleKind::CombatLimit));
    rules
        .iter()
        .filter_map(|id| {
            if let Governed::CombatLimit { attackers, .. } = t.rule(id).what {
                attackers.map(usize::from)
            } else {
                None
            }
        })
        .min()
        .unwrap_or(usize::MAX)
}

/// The maximum number of blockers `player` may declare this combat ([CR 509.1b]): no more than
/// any restriction allows, nor than they can pay a cost to block for ([`block_cost::most`]).
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
#[cold]
#[inline(never)]
fn block_limit<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> u8 {
    let rules = combat_rules_for(s, t, player).common(t.rules_of(RuleKind::CombatLimit));
    rules
        .iter()
        .filter_map(|id| {
            if let Governed::CombatLimit { blockers, .. } = t.rule(id).what {
                blockers
            } else {
                None
            }
        })
        .min()
        .unwrap_or(u8::MAX)
        .min(block_cost::most(s, t, player))
        .min(super::defenders::most(s))
}

/// Number of requirements `slot` can obey by attacking: its `MustAttack` requirements and those
/// of each group it is in ([`groups`]), if it is goaded those of each player who goaded it, those an effect makes of every creature
/// ([`attacks_others`]), and of its requirements to attack some players ([`attacks_player`]) those that attacking the
/// best of the defending players obeys
/// ([`goad::obeyed_by_attacking`]), or if they are more those that attacking the best permanent
/// obeys ([`attacks_permanent`]). None for a creature that owes a cost wherever it may attack
/// ([`attackable::always_pays`], [`attack_parts::owes`]).
#[cold]
#[inline(never)]
fn must_attack_count<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Result<u32, Full> {
    must_attack_count_at(s, t, slot, Aim::Best)
}

/// What a creature whose requirements are counted attacks ([`must_attack_count_at`]).
#[derive(Clone, Copy)]
enum Aim<S> {
    /// The defending player or the permanent attacking whom obeys the most of them.
    Best,
    /// This defending player.
    Player(Seat),
    /// This planeswalker or battle, which obeys none of the requirements to attack a player.
    Permanent(S),
    /// What it attacked has left.
    Nothing,
}

/// [`must_attack_count`] of the creature in `slot` attacking `aim`, which costs it nothing.
#[cold]
#[inline(never)]
fn must_attack_count_at<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    aim: Aim<L::Slot>,
) -> Result<u32, Full> {
    if attack_parts::owes(s, t, slot) || attackable::always_pays(s, t, slot)? {
        return Ok(0);
    }
    let on = combat_rules_on(s, t, slot);
    let must_attack = on.common(t.rules_of(RuleKind::MustAttack));
    let toward_players = if must_attack.is_empty() {
        must_attack
    } else {
        attacks_player::aimed_rules(t, must_attack)
    };
    let own = combat_requirement_count(s, t, slot, must_attack.without(toward_players));
    let mut count = u32::try_from(own).expect("fewer requirements than fit in u32")
        + groups::count(s, t, slot, RuleKind::MustAttack);
    let goaded = !on.common(t.rules_of(RuleKind::Goaded)).is_empty();
    let others = attacks_others::count(s, t, slot);
    if goaded
        || !toward_players.is_empty()
        || others > 0
        || attacks_player::of_hosts(s, t, slot, None) > 0
        || !t.rules_of(RuleKind::AttacksPermanent).is_empty()
    {
        count += others;
        let goaders = if goaded {
            goad::goaders_of(s, t, slot)
        } else {
            crate::PlayerSet::default()
        };
        let toward = |player| {
            attacks_player::obeyed_by(s, t, slot, toward_players, player)
                + attacks_player::of_hosts(s, t, slot, Some(player))
                + attacks_others::obeyed_by(s, t, slot, player)
        };
        count += match aim {
            Aim::Best => goad::obeyed_by_attacking(s, t, slot, goaders, toward)?
                .max(goaders.count() + attacks_permanent::best(s, t, slot)?),
            Aim::Player(player) => {
                goaders.count() + goad::of_a_player(s, t, goaders, player, &toward)?
            }
            Aim::Nothing => goaders.count(),
            Aim::Permanent(attacked) => {
                goaders.count() + attacks_permanent::obeyed_by(s, t, slot, attacked)
            }
        };
    }
    Ok(count)
}

/// Whether `slot` cannot attack alone ([CR 508.1c]).
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
#[cold]
#[inline(never)]
pub(super) fn cant_attack_alone<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let rules = combat_rules_on(s, t, slot).common(t.rules_of(RuleKind::Alone));
    rules
        .iter()
        .any(|id| matches!(t.rule(id).what, Governed::Alone { attack: true, .. }))
}

/// Whether `slot` cannot block alone ([CR 509.1b]).
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
#[cold]
#[inline(never)]
fn cant_block_alone<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let rules = combat_rules_on(s, t, slot).common(t.rules_of(RuleKind::Alone));
    rules
        .iter()
        .any(|id| matches!(t.rule(id).what, Governed::Alone { block: true, .. }))
}

/// An eligible attacker and the rules that apply if it is selected.
#[derive(Clone, Copy)]
struct AttackPick<S> {
    slot: S,
    required: u32,
    alone: bool,
    power: i64,
    needs_greater: bool,
}

impl<S: SlotId> AttackPick<S> {
    /// The creature in `slot`, with the requirements it obeys by attacking if `required`.
    fn of<L: Layout<Slot = S>>(
        s: &State<L>,
        t: &GameTable,
        slot: S,
        required: bool,
    ) -> Result<AttackPick<S>, Full> {
        let required = if required {
            must_attack_count(s, t, slot)?
        } else {
            0
        };
        let has_alone = !t.rules_of(RuleKind::Alone).is_empty();
        let alone = has_alone && cant_attack_alone(s, t, slot);
        let needs_greater = has_alone && needs_greater_power_to_attack(s, t, slot);
        let power = if has_alone {
            s.power(t, slot).to_i64()
        } else {
            0
        };
        Ok(AttackPick {
            slot,
            required,
            alone,
            power,
            needs_greater,
        })
    }
}

/// The parts of an attack declaration shared by every proposed pick of the same decision.
#[derive(Clone)]
struct AttackBoard<S: SlotId> {
    declared: Bitboard<S>,
    chosen: Chosen,
    limit: usize,
    /// How many of the eligible creatures can attack for free, if only so many can: no more of them
    /// are required to attack (see CR 508.1d).
    free: Option<usize>,
    paying: u64,
    eligible: Vec<AttackPick<S>>,
}

impl<S: SlotId> AttackBoard<S> {
    /// Maximum requirements a legal completion with the optional extra attacker can obey.
    #[cold]
    #[inline(never)]
    fn best<L: Layout<Slot = S>>(
        &self,
        s: &State<L>,
        t: &GameTable,
        extra: Option<AttackPick<S>>,
        costs: Option<&AttackCosts<L>>,
    ) -> Result<Option<u32>, Full> {
        let mut chosen = self.chosen;
        let mut attackers = self.declared;
        if let Some(pick) = extra {
            chosen = chosen.with(pick.required, pick.alone, pick.power, pick.needs_greater);
            attackers.insert(pick.slot);
        }
        // Of a stack listed more than once, one token is the extra attacker.
        let skipped =
            extra.and_then(|extra| self.eligible.iter().position(|p| p.slot == extra.slot));
        let remaining = (self.eligible.iter().enumerate())
            .filter(|&(at, _)| Some(at) != skipped)
            .map(|(_, &pick)| pick);
        let counted =
            |pick: AttackPick<S>| (pick.required, pick.alone, pick.power, pick.needs_greater);
        let best = match costs {
            None => {
                let optional = match self.free {
                    None => remaining.map(counted).collect(),
                    Some(free) => (within(free, remaining.collect()).into_iter())
                        .map(counted)
                        .collect(),
                };
                best_of(self.limit, chosen, optional)
            }
            Some(costs) => {
                let paying = self.paying + u64::from(extra.is_some() && costs.new_attackers_pay());
                let mut remaining: Vec<_> = remaining.collect();
                if let Some(free) = self.free {
                    remaining = within(free, remaining);
                }
                let remaining = remaining.into_iter();
                best_paid_attack(
                    s, t, costs, self.limit, chosen, attackers, paying, remaining,
                )?
            }
        };
        Ok(best)
    }
}

/// `picks` with only `free` of them, those that obey the most, required to attack: there are no
/// more places to attack for free.
fn within<S: SlotId>(free: usize, mut picks: Vec<AttackPick<S>>) -> Vec<AttackPick<S>> {
    vellum_kernel::sorting::by_key(&mut picks, |pick| std::cmp::Reverse(pick.required));
    for pick in picks.iter_mut().skip(free) {
        pick.required = 0;
    }
    picks
}

/// [`AttackBoard::best`] with a cost to attack in force: `chosen` and `attackers` are the creatures
/// declared with the candidate, of which `paying` attack at a cost.
///
/// With no free target to attack instead, every requirement is waived, so the question is
/// only whether a legal completion can be paid for. Adding an attacker never makes one cheaper,
/// so the declaration itself is the completion to test, or with one more attacker if its one
/// creature can't attack alone.
///
/// With a free target, creatures declared from now on attack it, but those that will tap take
/// their mana from what pays for the creatures already attacking at a cost.
/// The search counts such creatures by the mana they would take away. The rest are added
/// as freely as with no cost.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn best_paid_attack<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    costs: &AttackCosts<L>,
    limit: usize,
    chosen: Chosen,
    attackers: Bitboard<L::Slot>,
    paying: u64,
    eligible: impl Iterator<Item = AttackPick<L::Slot>>,
) -> Result<Option<u32>, Full> {
    if chosen.count > limit {
        return Ok(None);
    }
    if costs.new_attackers_pay() {
        if chosen.count == 0 {
            return Ok(Some(0));
        }
        if !costs.pays(s, t, paying, attackers)? {
            return Ok(None);
        }
        if chosen.needs_greater_unmet() {
            if chosen.count >= limit {
                return Ok(None);
            }
            let need = chosen.max_need.expect("unmet need");
            for other in eligible {
                if !other.needs_greater && other.power > need {
                    let mut with_other = attackers;
                    with_other.insert(other.slot);
                    if costs.pays(s, t, paying + 1, with_other)? {
                        return Ok(Some(0));
                    }
                }
            }
            return Ok(None);
        }
        if chosen.count == 1 && chosen.sole_alone {
            if limit < 2 {
                return Ok(None);
            }
            for other in eligible {
                if other.needs_greater && chosen.max_power.is_none_or(|m| m <= other.power) {
                    continue;
                }
                let mut with_other = attackers;
                with_other.insert(other.slot);
                if costs.pays(s, t, paying + 1, with_other)? {
                    return Ok(Some(0));
                }
            }
            return Ok(None);
        }
        return Ok(Some(0));
    }
    if paying == 0 {
        let optional = eligible
            .map(|pick| (pick.required, pick.alone, pick.power, pick.needs_greater))
            .collect();
        return Ok(best_of(limit, chosen, optional));
    }
    if !costs.pays(s, t, paying, attackers)? {
        return Ok(None);
    }

    let mut classes: Vec<SourceClass<L::Slot>> = Vec::new();
    let mut free = Vec::new();
    for AttackPick {
        slot,
        required,
        power,
        needs_greater,
        ..
    } in eligible
    {
        let Some(source) = costs.tapped_source(s, t, slot) else {
            free.push((required, false, power, needs_greater));
            continue;
        };
        if let Some(class) = classes.iter_mut().find(|class| {
            class.source == source
                && (source != AttackSource::Rich || interchangeable(s, class.members[0].0, slot))
        }) {
            class.members.push((slot, required, power, needs_greater));
        } else {
            classes.push(SourceClass {
                source,
                members: vec![(slot, required, power, needs_greater)],
            });
        }
    }
    for class in &mut classes {
        // Given a count to exclude from the funds, take the attackers that obey the most
        // requirements. At least one attacker already attacks the player, so none of these
        // creatures would attack alone.
        vellum_kernel::sorting::by_key(&mut class.members, |&(_, required, _, _)| {
            std::cmp::Reverse(required)
        });
    }
    classes.sort_unstable_by_key(|class| std::cmp::Reverse(class.members[0].1));
    let search = PaidAttackSearch {
        limit,
        free: &free,
        pays: |attackers| costs.pays(s, t, paying, attackers),
    };
    let mut best = None;
    search.visit(&classes, chosen, attackers, &mut best)?;
    Ok(best)
}

struct SourceClass<S> {
    source: AttackSource,
    members: Vec<(S, u32, i64, bool)>,
}

struct PaidAttackSearch<'a, P> {
    limit: usize,
    free: &'a [attack_scores::OptionalPick],
    pays: P,
}

impl<P> PaidAttackSearch<'_, P> {
    /// The declared attack is payable on entry. Stop a branch if its best completion with
    /// unlimited mana cannot improve the result. Stop taking members of a class when adding
    /// the next member makes payment impossible.
    fn visit<S: SlotId>(
        &self,
        classes: &[SourceClass<S>],
        chosen: Chosen,
        attackers: Bitboard<S>,
        best: &mut Option<u32>,
    ) -> Result<(), Full>
    where
        P: Fn(Bitboard<S>) -> Result<bool, Full>,
    {
        *best = (*best).max(best_of(self.limit, chosen, self.free.to_vec()));
        if classes.is_empty() || chosen.count == self.limit {
            return Ok(());
        }
        let mut all = self.free.to_vec();
        all.extend(classes.iter().flat_map(|class| {
            class
                .members
                .iter()
                .map(|&(_, req, power, ng)| (req, false, power, ng))
        }));
        let upper = best_of(self.limit, chosen, all);
        for (i, class) in classes.iter().enumerate() {
            let mut chosen = chosen;
            let mut attackers = attackers;
            for &(slot, required, power, ng) in class.members.iter().take(self.limit - chosen.count)
            {
                // An optional attacker can only help if the first attacker needs company or greater power.
                if required == 0
                    && !chosen.needs_greater_unmet()
                    && (chosen.count > 1 || !chosen.sole_alone || !self.free.is_empty())
                {
                    break;
                }
                if *best >= upper {
                    return Ok(());
                }
                attackers.insert(slot);
                if !(self.pays)(attackers)? {
                    break;
                }
                chosen = chosen.with(required, false, power, ng);
                self.visit(&classes[i + 1..], chosen, attackers, best)?;
            }
        }
        Ok(())
    }
}
