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

use super::attack_cost::{self, AttackCosts};
use super::crowded as limits;
use super::shared_attack::declarable;
use super::unattackable::limits_possible;
use super::{
    attack_parts, attackable, attacks_others, attacks_permanent, attacks_player, block_cost,
};
use super::{banding, can_block, eligible_blockers_with};
use crate::PlayerSet;
use crate::actions::goad;
use crate::bitboard::Bitboard;
use crate::continuous::combat_rules::{
    combat_requirement_count, combat_rules_for, combat_rules_on,
};
use crate::continuous::rule_change::groups;
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{AttackTarget, RuleKind, State};
use crate::table::{Capability, GameTable};
use vellum_card::Governed;
use vellum_kernel::stacks::TokenMultiplicity as _;

mod attack_scores;
mod blocks;
mod board;
mod company;
mod crowded;
mod declaration;
mod forced;
mod hosts;
mod if_others;
mod if_this;
mod one_attacker;
mod places;
mod solitary;
mod together;
mod toll;
mod unless_also;

pub(super) use attack_scores::needs_greater_power_to_attack;
use attack_scores::{Chosen, attack_greater_power_unmet, needs_greater_power_to_block};
use blocks::BlockBoard;
pub(crate) use blocks::could_be_blocked_by;
use board::{AttackBoard, AttackPick};
use company::declared_short;
use declaration::{Declaration, always_paying};
pub(super) use forced::note_attackers;
pub(super) use hosts::keep_targets;
use places::free_places;
pub(super) use places::leaves_a_requirement;
use solitary::company_to_block;
pub use solitary::only_attacks_alone;
pub(super) use solitary::{company_to_attack, may_join};
pub(super) use unless_also::{Also, Partners, has_partners};

/// Populates the legal attacker picks (including `Opt::Done` and banding options) when
/// [`Capability::CombatRequirements`] is set ([CR 508.1c], [CR 508.1d]).
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
/// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
#[cold]
#[inline(never)]
pub(super) fn attack_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    list: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if crowded::applies(s, t) {
        return crowded::attack_options(s, t, list);
    }
    let attackers = collapse(s, declarable(s, t));
    let declared = attack_cost::attacking(s);
    let has_alone = !t.rules_of(RuleKind::Alone).is_empty();
    let count = usize::try_from(s.each_token(declared).count()).unwrap_or(usize::MAX);
    let mut limit = attack_limit(s, t);
    if limits::possible(t)
        && let Some(places) = limits::places_left(s, t)?
    {
        let places = usize::try_from(places).unwrap_or(usize::MAX);
        limit = limit.min(count.saturating_add(places));
    }
    // With no room for another attacker, the requirements already obeyed are maximal.
    if !has_alone && (count >= limit || attackers.is_empty()) {
        if count <= limit {
            list.push(Opt::Done)?;
        }
        return Ok(());
    }
    let costs = AttackCosts::of(s, t)?;
    let costs = costs.as_ref();
    let always_pay = if costs.is_some() {
        always_paying(s, t, declared)?
    } else {
        Bitboard::EMPTY
    };
    let waived = costs.is_some_and(AttackCosts::waives);
    // The players some creature must still attack, which is a requirement of no one creature.
    let unmet = if waived {
        Vec::new()
    } else {
        hosts::unmet(s, t, declared)
    };
    let conditional = toll::conditional_possible(s, t);
    let has_requirement = !waived
        && (conditional
            || together::possible(s, t)
            || !unmet.is_empty()
            || !(t.rules_of(RuleKind::MustAttack))
                .union(t.rules_of(RuleKind::Goaded))
                .union(t.rules_of(RuleKind::AttacksOthers))
                .union(t.rules_of(RuleKind::AttacksPermanent))
                .union(t.rules_of(RuleKind::AttacksHostsController))
                .is_empty());
    let must_attack = one_attacker::demanded(s, t, count);
    let mut joining = Vec::new();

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
                        let payable = if always_pay.contains(slot) {
                            attackable::payable(s, t, slot)?
                        } else {
                            costs.pays_with_pick(s, t, paying, declared, slot)?
                        };
                        if payable {
                            kept.insert(slot);
                        }
                    }
                }
            }
        }
        let done = count <= limit && !(must_attack && one_attacker::possible(s, t)?);
        (done, kept)
    } else {
        let declaration = Declaration {
            attackers,
            declared,
            limit,
            costs,
            always_pay,
            unmet,
            has_requirement,
            conditional,
            must_attack,
        };
        let picks = declaration.picks(s, t)?;
        joining = picks.joining;
        (picks.done, picks.kept)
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
        let short = has_alone && declared_short(s, t, declared, count);
        let greater_unmet = has_alone
            && (attack_greater_power_unmet(s, t, declared)
                || unless_also::unmet(s, t, declared, true));
        (
            done || (payable.is_empty() && count <= limit && !short && !greater_unmet),
            payable,
        )
    } else {
        (done, kept)
    };
    // A creature that needs one with greater power beside it may have taken its last place.
    if done || (kept.is_empty() && (limits::possible(t) || s.shares_turns())) {
        list.push(Opt::Done)?;
    }
    Candidates::<L>::extend_options(list, kept, |out, slot| {
        out.push(Opt::attack(slot))?;
        if L::Multiplicity::SUPPORTED && !has_alone && !has_requirement {
            let mult = s.multiplicity(slot);
            let owes_for_itself = mult > 1
                && (attack_parts::owes(s, t, slot) || attack_cost::attacks_one_by_one(s, t, slot));
            // A stack may be too many for the one planeswalker that is free to attack.
            if mult > 1
                && !owes_for_itself
                && attack_parts::whole_stack_fits(s, t, slot)
                && !(limits_possible(t) && (costs.is_some() || limits::possible(t)))
                && count.saturating_add(usize::try_from(mult).unwrap_or(usize::MAX)) <= limit
            {
                let payable = match costs {
                    None => true,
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
            let mut fits = joining.is_empty();
            for joining in &joining {
                fits = fits || joining.allows(s, t, slot, first, costs)?;
            }
            if !fits {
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
        && blockers_against(s, t, player, attackers).any(|slot| {
            block_cost::pays_for_a_block(s, t, player, slot, attackers)
                && attack_parts::blocks::payable_beside(s, t, player, &[slot])
        })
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

/// The maximum number of attackers the active player, or the team whose turn it is, may declare this
/// combat ([CR 508.1c]).
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
#[cold]
#[inline(never)]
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
        .unwrap_or(usize::MAX)
}

/// The maximum number of blockers `players` may declare together this combat ([CR 509.1b]): no more
/// than any restriction allows, nor, for one player, than they can pay a cost to block for
/// ([`block_cost::most`]). Of a team each player pays for their own creatures, so what each can pay is
/// no limit on the team ([`blocks`]).
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
#[cold]
#[inline(never)]
fn block_limit<L: Layout>(s: &State<L>, t: &GameTable, players: PlayerSet) -> u8 {
    let mut limit = u8::MAX;
    for player in players.in_seat_order() {
        let rules = combat_rules_for(s, t, player).common(t.rules_of(RuleKind::CombatLimit));
        for id in rules.iter() {
            if let Governed::CombatLimit {
                blockers: Some(blockers),
                ..
            } = t.rule(id).what
            {
                limit = limit.min(blockers);
            }
        }
    }
    if let Some(player) = players.sole() {
        limit.min(block_cost::most(s, t, player))
    } else {
        limit
    }
}

/// Whether the blocks declared so far, by the players named as done, are a legal declaration as they
/// stand, with nothing to be added by anyone ([CR 509.1b], [CR 509.1c]). `player` is one of those who
/// block together.
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
#[cold]
#[inline(never)]
pub(super) fn blocks_stand<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<bool, Full> {
    if !t.can(Capability::CombatRequirements) {
        return Ok(true);
    }
    let board = BlockBoard::of(s, t, player);
    Ok(board.options(s, t, Bitboard::EMPTY)?.0)
}

/// Number of requirements `slot` can obey by attacking: its `MustAttack` requirements and those
/// of each group it is in ([`groups`]), those that count once any creature attacks ([`toll::conditional`]), if it is goaded those of each player who goaded it, those an effect makes of every creature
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

/// Whether the creature in `slot` could attack and has to, for free: no cost of another creature may
/// tap it then ([`attack_parts`]).
#[cold]
#[inline(never)]
pub(super) fn has_to_attack<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let d = s.derived(slot);
    !crate::continuous::combat_rules::sickness_stops(s, t, slot, d.keywords)
        && !crate::continuous::combat_rules::defender_stops(s, t, slot)
        && !crate::continuous::rule_change::cant_attack(s, t, slot)
        && must_attack_count(s, t, slot).is_ok_and(|count| count > 0)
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
        + groups::count(s, t, slot, RuleKind::MustAttack)
        + toll::conditional(s, t, slot);
    let goaders = s.goaders_of(t, slot);
    let others = attacks_others::count(s, t, slot);
    if !goaders.is_empty()
        || !toward_players.is_empty()
        || others > 0
        || attacks_player::of_hosts(s, t, slot, None) > 0
        || !t.rules_of(RuleKind::AttacksPermanent).is_empty()
    {
        count += others;
        let toward = |player| {
            attacks_player::obeyed_by(s, t, slot, toward_players, player)
                + attacks_player::of_hosts(s, t, slot, Some(player))
                + attacks_player::of_effects_on_controller(s, t, slot, player)
                + attacks_others::obeyed_by(s, t, slot, player)
        };
        count += match aim {
            Aim::Best => goad::obeyed_by_attacking(s, t, slot, goaders, toward)?
                .max(goaders.count() + attacks_permanent::best(s, t, slot)?),
            Aim::Player(player) => {
                goaders.count() + goad::of_a_player(s, t, slot, goaders, player, &toward)?
            }
            Aim::Nothing => goaders.count(),
            Aim::Permanent(attacked) => {
                goaders.count() + attacks_permanent::obeyed_by(s, t, slot, attacked)
            }
        };
    }
    Ok(count)
}
