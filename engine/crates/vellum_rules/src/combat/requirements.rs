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
    own_cost,
};
use super::{banding, can_block, eligible_attackers, eligible_blockers_with};
use crate::actions::goad;
use crate::bitboard::Bitboard;
use crate::continuous::combat_rules::{
    combat_requirement_count, combat_rules_for, combat_rules_on,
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
use vellum_kernel::stacks::TokenMultiplicity as _;

mod attack_scores;
mod blocks;
mod hosts;
mod places;

use attack_scores::best_of;
use blocks::{BlockBoard, Paying};
pub(super) use hosts::keep_targets;
use hosts::{Hosts, Joining};
use places::free_places;
pub(super) use places::leaves_a_requirement;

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
            if attackable::always_pays(s, t, slot)? {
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
            chosen = chosen.with(pick.required, pick.alone);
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
                .filter(|&slot| !always_pay.contains(slot))
                .map(rules)
                .collect::<Result<_, _>>()?,
        };
        let hosts = Hosts::of(s, t, unmet, &mut board.eligible, costs)?;
        let goal = hosts.best(&board, s, t, None, costs)?.unwrap_or(0);
        let done = chosen.count <= limit
            && !(chosen.count == 1 && chosen.sole_alone)
            && chosen.obeyed >= goal;
        let mut kept = Bitboard::EMPTY;
        for &pick in &board.eligible {
            if attackers.contains(pick.slot)
                && (hosts.best(&board, s, t, Some(pick), costs)?)
                    .max(board.beside_a_payer(&hosts, s, t, pick, always_pay, costs)?)
                    .is_some_and(|n| n >= goal)
            {
                kept.insert(pick.slot);
            }
        }
        for slot in s.battlefield().iter().copied() {
            if always_pay.contains(slot)
                && attackers.contains(slot)
                && attackable::payable(s, t, slot)?
                && (hosts.best(&board, s, t, Some(rules(slot)?), costs)?)
                    .max(board.beside_a_payer(&hosts, s, t, rules(slot)?, always_pay, costs)?)
                    .is_some_and(|n| n >= goal)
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
        (
            done || (payable.is_empty() && count <= limit && !alone),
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
                && !(attack_parts::owes(s, t, slot) || own_cost::owes(s, t, slot))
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
    let (done, kept) = match Paying::of(s, t, player)? {
        Some(paying) => paying.options(able),
        None => board.options(s, t, able),
    };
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
    let player = s.controller(blocker);
    if let Some(paying) = Paying::of(s, t, player)? {
        return Ok(paying.targets(blocker));
    }
    let board = BlockBoard::of(s, t, player);
    let attackers = collapse(s, board.legal_targets(s, t, blocker));
    Ok(board.targets(s, t, blocker, attackers))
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
    let mut able = blockers_against(s, t, player, attackers);
    if own_cost::possible(t) {
        return able.any(|blocker| block_cost::most(s, t, player, &[blocker]) > 0);
    }
    able.next().is_some() && block_cost::most(s, t, player, &[]) > 0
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
/// any restriction allows, nor than they can pay a cost to block for ([`block_cost::most`]) with
/// `payers` among the blockers, creatures that owe a cost of their own.
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
#[cold]
#[inline(never)]
fn block_limit<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, payers: &[L::Slot]) -> u8 {
    // A refusal to pay for creatures that owe a cost of their own bars those, not the others.
    let refused = if own_cost::possible(t) && !block_cost::in_force(s, t, player) {
        u8::MAX
    } else {
        super::defenders::most(s)
    };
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
        .min(block_cost::most(s, t, player, payers))
        .min(refused)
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

/// The creatures a declaration of attackers already has, as the requirements solver counts
/// them: how many, whether the first can't attack alone, and how many requirements they obey.
#[derive(Clone, Copy, Default)]
struct Chosen {
    count: usize,
    sole_alone: bool,
    obeyed: u32,
}

impl Chosen {
    /// The same with one more creature, which obeys `required` requirements by attacking.
    fn with(self, required: u32, alone: bool) -> Chosen {
        Chosen {
            count: self.count + 1,
            sole_alone: if self.count == 0 {
                alone
            } else {
                self.sole_alone
            },
            obeyed: self.obeyed + required,
        }
    }
}

/// An eligible attacker and the rules that apply if it is selected.
#[derive(Clone, Copy)]
struct AttackPick<S> {
    slot: S,
    required: u32,
    alone: bool,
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
        let alone = !t.rules_of(RuleKind::Alone).is_empty() && cant_attack_alone(s, t, slot);
        Ok(AttackPick {
            slot,
            required,
            alone,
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
            chosen = chosen.with(pick.required, pick.alone);
            attackers.insert(pick.slot);
        }
        // Of a stack listed more than once, one token is the extra attacker.
        let skipped =
            extra.and_then(|extra| self.eligible.iter().position(|p| p.slot == extra.slot));
        let remaining = (self.eligible.iter().enumerate())
            .filter(|&(at, _)| Some(at) != skipped)
            .map(|(_, &pick)| pick);
        let counted = |pick: AttackPick<S>| (pick.required, pick.alone);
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

    /// The most requirements a declaration obeys that has `pick`, a creature that can't attack
    /// alone, with one creature of `payers` that owes a cost of its own ([`own_cost`]) for company.
    /// `None` if there is no such declaration, or if `pick` needs no company.
    #[cold]
    #[inline(never)]
    fn beside_a_payer<L: Layout<Slot = S>>(
        &self,
        hosts: &Hosts,
        s: &State<L>,
        t: &GameTable,
        pick: AttackPick<S>,
        payers: Bitboard<S>,
        costs: Option<&AttackCosts<L>>,
    ) -> Result<Option<u32>, Full> {
        let mut best = None;
        if !pick.alone || self.chosen.count > 0 || !own_cost::possible(t) {
            return Ok(best);
        }
        for &payer in s.battlefield() {
            if payer == pick.slot || !payers.contains(payer) || !own_cost::owes(s, t, payer) {
                continue;
            }
            let mut with_payer = self.clone();
            with_payer.declared.insert(payer);
            with_payer.chosen = self.chosen.with(0, false);
            with_payer.paying += u64::from(costs.is_some_and(AttackCosts::new_attackers_pay));
            best = best.max(hosts.best(&with_payer, s, t, Some(pick), costs)?);
        }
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
        if chosen.count == 1 && chosen.sole_alone {
            if limit < 2 {
                return Ok(None);
            }
            for other in eligible {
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
    if costs.free(s, t, paying, attackers)? {
        let optional = eligible.map(|pick| (pick.required, pick.alone)).collect();
        return Ok(best_of(limit, chosen, optional));
    }
    if !costs.pays(s, t, paying, attackers)? {
        return Ok(None);
    }

    let mut classes: Vec<SourceClass<L::Slot>> = Vec::new();
    let mut free = Vec::new();
    for AttackPick { slot, required, .. } in eligible {
        let Some(source) = costs.tapped_source(s, t, slot) else {
            free.push((required, false));
            continue;
        };
        if let Some(class) = classes.iter_mut().find(|class| {
            class.source == source
                && (source != AttackSource::Rich || interchangeable(s, class.members[0].0, slot))
        }) {
            class.members.push((slot, required));
        } else {
            classes.push(SourceClass {
                source,
                members: vec![(slot, required)],
            });
        }
    }
    for class in &mut classes {
        // Given a count to exclude from the funds, take the attackers that obey the most
        // requirements. At least one attacker already attacks the player, so none of these
        // creatures would attack alone.
        vellum_kernel::sorting::by_key(&mut class.members, |&(_, required)| {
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
    members: Vec<(S, u32)>,
}

struct PaidAttackSearch<'a, P> {
    limit: usize,
    free: &'a [(u32, bool)],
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
        all.extend(
            classes
                .iter()
                .flat_map(|class| class.members.iter().map(|&(_, req)| (req, false))),
        );
        let upper = best_of(self.limit, chosen, all);
        for (i, class) in classes.iter().enumerate() {
            let mut chosen = chosen;
            let mut attackers = attackers;
            for &(slot, required) in class.members.iter().take(self.limit - chosen.count) {
                // An optional attacker can only help if the first attacker needs company.
                if required == 0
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
                chosen = chosen.with(required, false);
                self.visit(&classes[i + 1..], chosen, attackers, best)?;
            }
        }
        Ok(())
    }
}
