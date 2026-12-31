//! "Each opponent must attack you or a planeswalker you control with at least one creature each
//! combat if able." ([`vellum_card::Governed::MustAttackYouOrPlaneswalkers`]): requirements of the
//! declaration of attackers as a whole, which count with those of each creature (see
//! [CR 508.1d]): "If the number of requirements that are being obeyed is fewer than the maximum
//! possible number of requirements that could be obeyed without disobeying any restrictions, the
//! declaration of attackers is illegal."
//!
//! The controller of a permanent that says it is a *host* here. One creature that attacks the
//! host, or a planeswalker the host controls, obeys the requirement of each permanent of that
//! host. The creature may obey fewer requirements of its own there than elsewhere, as one that the
//! host goaded does, so the most a declaration can obey is the best over the ways to send one
//! creature to each host, or none ([`Hosts::best`]).
//!
//! A creature that could attack the host only at a cost is not sent (see [CR 508.1d]): "If a
//! creature can't attack unless a player pays a cost, that player is not required to pay that
//! cost, even if attacking with that creature would increase the number of requirements being
//! obeyed." One the player chooses to pay for obeys the requirement all the same.
//!
//! In a game with no card that says it, [`unmet`] is one test and [`Hosts::best`] another.
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//!
//! Implements: none. Counts the requirements of the declaration of attackers (CR 508.1).

use super::company::list_tokens;
use super::crowded;
use super::one_attacker;
use super::solitary::may_join;
use super::together::Scene;
use super::{
    Aim, AttackBoard, AttackPick, Chosen, attack_limit, free_places, must_attack_count_at,
};
use crate::bitboard::Bitboard;
use crate::combat::attack_cost::{self, AttackCosts};
use crate::combat::attack_parts;
use crate::combat::crowded as limits;
use crate::combat::shared_attack::{may_declare, of_player, payer_of};
use crate::combat::unattackable::{keep_room, limits_possible};
use crate::combat::{attackable, eligible_attackers};
use crate::continuous::combat_rules::attacks_for_free;
use crate::continuous::rule_change::makers;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::{Seat, SlotId};
use crate::layout::{Layout, Queue};
use crate::state::{AttackTarget, RuleKind, State};
use crate::table::GameTable;
use vellum_card::Governed;
use vellum_kernel::stacks::TokenMultiplicity as _;

/// A defending player whom an active player must attack with at least one creature. Where teams share
/// their turns, each active player has requirements of their own, and also those to attack anything at
/// all ([`super::one_attacker`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Host {
    /// Whose creature must attack.
    pub(super) by: Seat,
    /// Whom it must attack. `None` for a requirement that any attack obeys.
    pub(super) player: Option<Seat>,
    /// How many permanents of theirs say so, each a requirement of its own.
    pub(super) permanents: u8,
}

impl Host {
    /// Whether a creature of `by` attacking `attacked`, or something of theirs, meets it.
    pub(super) fn is_met_by(self, by: Seat, attacked: Option<Seat>) -> bool {
        self.by == by && (self.player.is_none() || self.player == attacked)
    }
}

/// The hosts that none of `attackers` attacks yet. None, after one test, in a game with no card
/// that makes a player one.
#[inline]
pub(super) fn unmet<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attackers: Bitboard<L::Slot>,
) -> Vec<Host> {
    if t.rules_of(RuleKind::MustAttackYouOrPlaneswalkers)
        .is_empty()
    {
        Vec::new()
    } else {
        unmet_in_force(s, t, attackers)
    }
}

/// [`unmet`] in a game with a card that says it.
#[cold]
#[inline(never)]
fn unmet_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attackers: Bitboard<L::Slot>,
) -> Vec<Host> {
    let mut hosts: Vec<Host> = Vec::new();
    for by in s.active_players().in_seat_order() {
        unmet_by(s, t, of_player(s, attackers, by), by, &mut hosts);
    }
    if s.shares_turns() {
        // These come last, so that a creature sent to a host obeys them too ([`Hosts::best_from`]).
        for by in s.active_players().in_seat_order() {
            if of_player(s, attackers, by).is_empty() && one_attacker::demanded_of(s, t, by) {
                hosts.push(Host {
                    by,
                    player: None,
                    permanents: 1,
                });
            }
        }
    }
    hosts
}

/// Adds to `hosts` those that the active player `by` must attack and that none of `attackers`, their
/// creatures, attacks.
fn unmet_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attackers: Bitboard<L::Slot>,
    by: Seat,
    hosts: &mut Vec<Host>,
) {
    for (_, id, you) in makers(s, t, RuleKind::MustAttackYouOrPlaneswalkers) {
        let rule = t.rule(id);
        if !matches!(rule.what, Governed::MustAttackYouOrPlaneswalkers)
            || !s.defending_players().contains(you)
            || !s.is_for(&rule.players, by, you)
        {
            continue;
        }
        if let Some(host) = (hosts.iter_mut()).find(|host| host.is_met_by(by, Some(you))) {
            host.permanents = host.permanents.saturating_add(1);
        } else if !attackers.any(|slot| {
            (s.object(slot).attack_target()).and_then(|target| attacked(s, target)) == Some(you)
        }) {
            hosts.push(Host {
                by,
                player: Some(you),
                permanents: 1,
            });
        }
    }
}

/// The player whose requirement a creature attacking `target` obeys: that player, or the
/// controller of that planeswalker.
pub(super) fn attacked<L: Layout>(s: &State<L>, target: AttackTarget<L>) -> Option<Seat> {
    match target {
        AttackTarget::Player(player) => Some(player),
        AttackTarget::Planeswalker(walker) => Some(s.controller(walker)),
        AttackTarget::Battle(_) | AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_) => {
            None
        }
    }
}

/// How many requirements of its own the creature in `slot` obeys by attacking `target`, which
/// costs it nothing.
pub(super) fn obeyed_at<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    target: AttackTarget<L>,
) -> Result<u32, Full> {
    let aim = match target {
        AttackTarget::Player(player) => Aim::Player(player),
        AttackTarget::Planeswalker(defender) | AttackTarget::Battle(defender) => {
            Aim::Permanent(defender)
        }
        AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_) => Aim::Nothing,
    };
    must_attack_count_at(s, t, slot, aim)
}

/// A creature that can be sent to some host.
struct Sent {
    /// Its place in [`AttackBoard::eligible`].
    at: usize,
    /// Whether tapping it may take away mana that the declaration needs, so that no other creature
    /// stands for it.
    funds: bool,
    /// For each host, how many of its own requirements it obeys by attacking them or a planeswalker
    /// of theirs. `None` if it can't without paying.
    toward: Vec<Option<u32>>,
}

/// The hosts no declared creature attacks, and the creatures that can still be sent to them.
pub(super) struct Hosts {
    unmet: Vec<Host>,
    creatures: Vec<Sent>,
}

impl Hosts {
    /// The hosts of `unmet`, with the creatures of `eligible` that can attack one for free. Each
    /// token of a stack may be sent to a host of its own, so a stack is listed in `eligible` once
    /// for each host it has a token for.
    pub(super) fn of<L: Layout>(
        s: &State<L>,
        t: &GameTable,
        unmet: Vec<Host>,
        eligible: &mut Vec<AttackPick<L::Slot>>,
        costs: Option<&AttackCosts<L>>,
    ) -> Result<Hosts, Full> {
        let mut creatures = Vec::new();
        if unmet.is_empty() {
            return Ok(Hosts { unmet, creatures });
        }
        if L::Multiplicity::SUPPORTED {
            list_tokens(s, eligible, unmet.len());
        }
        for (at, &AttackPick { slot, .. }) in eligible.iter().enumerate() {
            if attack_parts::owes(s, t, slot) {
                continue;
            }
            let mut toward = vec![None; unmet.len()];
            let mut targets = attackable::targets(s, t, slot)?;
            if limits_possible(t) {
                keep_room(s, t, slot, &mut targets);
            }
            for &opt in targets.as_slice() {
                let target = attack_cost::target_of(s, opt);
                let (by, attacked) = (payer_of(s, slot), attacked(s, target));
                if !(unmet.iter()).any(|host| host.is_met_by(by, attacked))
                    || !attacks_for_free(s, t, slot, target)?
                {
                    continue;
                }
                let own = obeyed_at(s, t, slot, target)?;
                for (host, toward) in unmet.iter().zip(&mut toward) {
                    if host.is_met_by(by, attacked) {
                        *toward = (*toward).max(Some(own));
                    }
                }
            }
            if toward.iter().any(Option::is_some) {
                let funds = costs.is_some_and(|costs| costs.tapped_source(s, t, slot).is_some());
                creatures.push(Sent { at, funds, toward });
            }
        }
        Ok(Hosts { unmet, creatures })
    }

    /// Whether every host is attacked, or there was none.
    #[inline]
    pub(super) fn is_empty(&self) -> bool {
        self.unmet.is_empty()
    }

    /// [`AttackBoard::best`], with the requirements to attack each host counted too: the most over
    /// each way to send one creature, or none, to each host.
    #[inline]
    pub(super) fn best<L: Layout>(
        &self,
        board: &AttackBoard<L::Slot>,
        s: &State<L>,
        t: &GameTable,
        extra: Option<AttackPick<L::Slot>>,
        costs: Option<&AttackCosts<L>>,
    ) -> Result<Option<u32>, Full> {
        if self.is_empty() {
            board.best(s, t, extra, costs)
        } else {
            self.best_from(0, board, s, t, extra, costs, &mut Vec::new())
        }
    }

    /// [`Hosts::best`] with the hosts before number `at` decided: each creature of `sent`, by its
    /// place in [`AttackBoard::eligible`], attacks one of them, and `board` and `extra` count what it obeys there.
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn best_from<L: Layout>(
        &self,
        at: usize,
        board: &AttackBoard<L::Slot>,
        s: &State<L>,
        t: &GameTable,
        extra: Option<AttackPick<L::Slot>>,
        costs: Option<&AttackCosts<L>>,
        sent: &mut Vec<usize>,
    ) -> Result<Option<u32>, Full> {
        let Some(host) = self.unmet.get(at) else {
            return board.best(s, t, extra, costs);
        };
        if host.player.is_none() {
            // Any attacker of that player obeys it: the creature counted for sure, or one sent to a host.
            let is_theirs = |slot| payer_of(s, slot) == host.by;
            let more = u32::from(host.permanents);
            if let Some(extra) = extra.filter(|extra| is_theirs(extra.slot)) {
                let extra = AttackPick {
                    required: extra.required + more,
                    ..extra
                };
                return self.best_from(at + 1, board, s, t, Some(extra), costs, sent);
            }
            let theirs = |at: &&usize| is_theirs(board.eligible[**at].slot);
            if let Some(&at_board) = sent.iter().find(theirs) {
                let mut board = board.clone();
                board.eligible[at_board].required += more;
                return self.best_from(at + 1, &board, s, t, extra, costs, sent);
            }
        }
        let mut best = self.best_from(at + 1, board, s, t, extra, costs, sent)?;
        // Of creatures alike in every way that counts, one is tried.
        let mut tried: Vec<&Sent> = Vec::new();
        let extra_at = extra
            .and_then(|extra| (board.eligible.iter()).position(|pick| pick.slot == extra.slot));
        let is_extra = |at| extra_at == Some(at);
        for creature in &self.creatures {
            let Some(own) = creature.toward[at] else {
                continue;
            };
            let pick = board.eligible[creature.at];
            let alike = |other: &&Sent| {
                let its = board.eligible[other.at];
                !creature.funds
                    && !other.funds
                    && its.counted() == pick.counted()
                    && other.toward == creature.toward
                    && !is_extra(creature.at)
                    && !is_extra(other.at)
            };
            if sent.contains(&creature.at) || tried.iter().any(alike) {
                continue;
            }
            tried.push(creature);
            let pick = AttackPick {
                required: own + u32::from(host.permanents),
                ..pick
            };
            let mut board = board.clone();
            board.eligible[creature.at] = pick;
            let extra = if is_extra(creature.at) {
                Some(pick)
            } else {
                extra
            };
            sent.push(creature.at);
            best = best.max(self.best_from(at + 1, &board, s, t, extra, costs, sent)?);
            sent.pop();
        }
        Ok(best)
    }

    /// The same without the requirements that `of` counts of each creature of `board`, wherever it
    /// attacks ([`AttackBoard::less`]).
    pub(super) fn less<S: SlotId>(&self, board: &AttackBoard<S>, of: &dyn Fn(S) -> u32) -> Hosts {
        let mut hosts = self.without(None);
        for creature in &mut hosts.creatures {
            let fewer = of(board.eligible[creature.at].slot);
            for own in creature.toward.iter_mut().flatten() {
                *own = own.saturating_sub(fewer);
            }
        }
        hosts
    }

    /// The same with the requirements that `of` counts too of each creature of `board`, wherever it
    /// attacks.
    pub(super) fn with_more<S: SlotId>(
        &self,
        board: &AttackBoard<S>,
        of: &dyn Fn(S) -> u32,
    ) -> Hosts {
        let mut hosts = self.without(None);
        for creature in &mut hosts.creatures {
            let more = of(board.eligible[creature.at].slot);
            for own in creature.toward.iter_mut().flatten() {
                *own += more;
            }
        }
        hosts
    }

    /// The same without the creature at `at` in [`AttackBoard::eligible`].
    fn without(&self, at: Option<usize>) -> Hosts {
        let creatures = (self.creatures.iter())
            .filter(|creature| Some(creature.at) != at)
            .map(|creature| Sent {
                at: creature.at,
                funds: creature.funds,
                toward: creature.toward.clone(),
            })
            .collect();
        Hosts {
            unmet: self.unmet.clone(),
            creatures,
        }
    }
}

/// What tells whether a creature may join a band while some host is still to be attacked: the
/// declaration so far and the most requirements it can still obey.
pub(super) struct Joining<S: SlotId> {
    pub(super) hosts: Hosts,
    pub(super) board: AttackBoard<S>,
    pub(super) goal: u32,
    /// Which creatures that must attack together the declaration ends up with some of.
    pub(super) scene: Scene<S>,
}

impl<S: SlotId> Joining<S> {
    /// Whether the most requirements can still be obeyed once the creature in `slot` attacks what
    /// `first`, a declared attacker, does.
    #[cold]
    #[inline(never)]
    pub(super) fn allows<L: Layout<Slot = S>>(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: S,
        first: S,
        costs: Option<&AttackCosts<L>>,
    ) -> Result<bool, Full> {
        let Some(target) = s.object(first).attack_target() else {
            return Ok(true);
        };
        if self.scene.leaves_out(slot) {
            return Ok(false);
        }
        let pick = AttackPick {
            required: if attacks_for_free(s, t, slot, target)? {
                obeyed_at(s, t, slot, target)? + self.scene.more(slot)
            } else {
                0
            },
            ..AttackPick::of(s, t, slot, false)?
        };
        let at = (self.board.eligible.iter()).position(|pick| pick.slot == slot);
        let best = (self.hosts.without(at)).best(&self.board, s, t, Some(pick), costs)?;
        Ok(best.is_some_and(|best| best >= self.goal))
    }
}

/// Keeps of the targets offered to `attacker`, just chosen, those that leave a declaration that
/// obeys the most requirements, and returns whether it decided that: false when each host is
/// attacked by another creature already, or when requirements ask nothing of this one, so that
/// only its own count ([`crate::actions::goad::keep_targets`]).
///
/// A target that costs something obeys none of the creature's own requirements, as
/// [`crate::actions::goad::keep_targets`] has it, and is measured by the free ones. The mana that
/// a creature declared later would take away by tapping is left out: the next pick counts it.
#[inline]
pub(in crate::combat) fn keep_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    targets: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<bool, Full> {
    if targets.len() < 2 {
        return Ok(false);
    }
    if limits::possible(t) && limits::in_force(s, t) {
        crowded::keep_targets(s, t, attacker, targets)?;
        return Ok(true);
    }
    if (t.rules_of(RuleKind::MustAttackYouOrPlaneswalkers)).is_empty() {
        return Ok(false);
    }
    keep_targets_in_force(s, t, attacker, targets)
}

/// [`keep_targets`] in a game with a card that makes a player a host.
#[cold]
#[inline(never)]
fn keep_targets_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    targets: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<bool, Full> {
    let declared = attack_cost::attacking(s);
    // The creature just chosen attacks the first defending player until its target is chosen.
    let unmet = unmet(s, t, declared.filter(|slot| slot != attacker));
    let costs = AttackCosts::of(s, t)?;
    if unmet.is_empty() || costs.as_ref().is_some_and(AttackCosts::waives) {
        return Ok(false);
    }
    let mut chosen = Chosen::default();
    for &slot in (s.battlefield().iter()).filter(|&&slot| declared.contains(slot)) {
        chosen = chosen.with(AttackPick::of(s, t, slot, false)?.counted());
    }
    let mut eligible = Vec::new();
    for slot in eligible_attackers::<L, false>(s, t) {
        if may_declare(s, slot)
            && may_join(s, t, declared, slot)
            && !attackable::always_pays(s, t, slot)?
        {
            eligible.push(AttackPick::of(s, t, slot, true)?);
        }
    }
    let free = if costs.is_some() && limits_possible(t) {
        free_places(s, t)?
    } else {
        None
    };
    let mut board = AttackBoard {
        declared,
        chosen,
        limit: attack_limit(s, t),
        free,
        paying: 0,
        eligible,
    };
    let creatures = board.eligible.clone();
    let mut values: Vec<(Opt<L>, u32)> = Vec::new();
    let mut most_for_free = None;
    for &opt in targets.as_slice() {
        let target = attack_cost::target_of(s, opt);
        let is_free = attacks_for_free(s, t, attacker, target)?;
        let host = attacked(s, target);
        let (met, unmet): (Vec<Host>, Vec<Host>) =
            (unmet.iter()).partition(|unmet| unmet.is_met_by(payer_of(s, attacker), host));
        // Each free place is a planeswalker with room for only so many, of which this takes one.
        board.free = free.map(|places| places.saturating_sub(usize::from(is_free)));
        board.eligible.clone_from(&creatures);
        let hosts = Hosts::of(s, t, unmet, &mut board.eligible, None)?;
        let rest = hosts.best(&board, s, t, None, None)?.unwrap_or(0);
        let own = if is_free {
            obeyed_at(s, t, attacker, target)?
        } else {
            0
        };
        let met: u32 = met.iter().map(|host| u32::from(host.permanents)).sum();
        let value = rest + own + met;
        if is_free {
            most_for_free = most_for_free.max(Some(value));
        }
        values.push((opt, value));
    }
    let Some(most) = most_for_free else {
        return Ok(false);
    };
    let mut kept: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for (opt, value) in values {
        if value >= most {
            kept.push(opt)?;
        }
    }
    *targets = kept;
    Ok(true)
}
