//! Blocker branch-and-bound solver for blocker picks and targets (see
//! [CR 509.1b], see [CR 509.1c], [CR 702.111b]).
//!
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//! [CR 702.111b]: https://yawgatog.com/resources/magic-rules/#R702111b
//!
//! Implements: none. Blocker search helper for `combat::requirements`.

use super::{
    Also, Partners, block_limit, company_to_block, is_blockable, needs_greater_power_to_block,
    unless_also,
};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Keywords, Types};
use crate::combat::defenders::{self, counts_against};
use crate::combat::{block_cost, block_team};
use crate::combat::{can_block, has};
use crate::continuous::combat_rules::{
    blocker_bounds, blocks_only_allows, combat_requirement_count, combat_rules_on,
    crowd_requirements, one_blocker_requirements, required_by_filter,
};
use crate::continuous::rule_change::groups;
use crate::engine::collapse;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;
use vellum_kernel::Number as _;

mod additional;
mod crowds;
mod filtered;
mod paid;
mod search;
mod single;
mod team;
use crowds::Crowds;
use search::best_block;
use single::SingleAttacker;

/// A proposed block: the blocker and the attacker it blocks.
type BlockPair<S> = (S, S);

/// The fewest and the most creatures that may block `attacker`. Menace sets a minimum of two
/// (CR 702.111b: "A creature with menace can't be blocked except by two or more creatures."),
/// and "can't be blocked except by N or more creatures" and "by more than N creatures" set
/// their own. All restrictions apply, so the largest minimum and the smallest maximum govern a
/// blocked attacker (see CR 509.1b).
#[cold]
#[inline(never)]
fn blocker_counts<L: Layout>(s: &State<L>, t: &GameTable, attacker: L::Slot) -> (u16, u16) {
    let menace = if has(s, attacker, Keywords::MENACE) {
        2
    } else {
        1
    };
    let (least, most) = blocker_bounds(s, t, attacker);
    (least.max(menace), most)
}

/// Whether the blocker in `slot` counts when the blocks of `players` are checked: one of their own
/// (see CR 802.4b).
fn counts_as_blocker<L: Layout>(s: &State<L>, slot: L::Slot, players: PlayerSet) -> bool {
    s.defending_players().count() == 1 || players.contains(s.controller(slot))
}

/// The requirements of the creatures of `players` to block one attacker each ([`RuleKind::BlocksIfAble`],
/// and [`RuleKind::MustBlockBy`] of the creatures its filter accepts), as (blocker, attacker) pairs, one for each requirement (see [CR 509.1c]): "The defending
/// player checks each creature they control to see whether it's affected by any requirements
/// (effects that say a creature must block, or that it must block if some condition is
/// met)." Only attackers among `attackers` count; one that has left the battlefield is no
/// longer the attacker the requirement named. Nothing in a game with no such requirement.
///
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
fn block_pairs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    players: PlayerSet,
    attackers: Bitboard<L::Slot>,
) -> Vec<BlockPair<L::Slot>> {
    let of_kind = t.rules_of(RuleKind::BlocksIfAble);
    let mut pairs = if of_kind.is_empty() {
        Vec::new()
    } else {
        pairs_in_force(s, t, players, attackers, of_kind)
    };
    if !t.rules_of(RuleKind::MustBlockBy).is_empty() {
        for &attacker in s.battlefield() {
            if attackers.contains(attacker) {
                let rules = combat_rules_on(s, t, attacker);
                let required = required_by_filter(s, t, attacker, players, rules);
                pairs.extend(required.into_iter().map(|blocker| (blocker, attacker)));
            }
        }
    }
    pairs
}

/// [`block_pairs`] in a game with a requirement to block one attacker.
#[cold]
#[inline(never)]
fn pairs_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    players: PlayerSet,
    attackers: Bitboard<L::Slot>,
    of_kind: Rules,
) -> Vec<BlockPair<L::Slot>> {
    let mut pairs = Vec::new();
    for &blocker in s.battlefield() {
        if !counts_as_blocker(s, blocker, players) {
            continue;
        }
        for id in combat_rules_on(s, t, blocker).common(of_kind).iter() {
            if t.rule(id).what.blocks_every_attacker() {
                for _ in s.object_rules_each(s.object_ref(blocker), Rules::NONE.with(id)) {
                    let all = s
                        .battlefield()
                        .iter()
                        .filter(|&&slot| attackers.contains(slot));
                    pairs.extend(all.map(|&attacker| (blocker, attacker)));
                }
                continue;
            }
            for attacker in s.rule_partners(s.object_ref(blocker), id) {
                if s.is_current(attacker) && attackers.contains(attacker.slot) {
                    pairs.push((blocker, attacker.slot));
                }
            }
        }
    }
    pairs
}

/// The creatures of `players` that must block if able, whatever they block
/// ([`RuleKind::BlocksAnyIfAble`]), each with how many requirements say so (see [CR 509.1c]):
/// "The defending player checks each creature they control to see whether it's affected by any
/// requirements (effects that say a creature must block, or that it must block if some condition
/// is met)." Nothing in a game with no such requirement.
///
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
fn must_block_any<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    players: PlayerSet,
) -> Vec<(L::Slot, u32)> {
    let of_kind = t.rules_of(RuleKind::BlocksAnyIfAble);
    if of_kind.is_empty() {
        return Vec::new();
    }
    must_block_in_force(s, t, players, of_kind)
}

/// [`must_block_any`] in a game with a requirement to block.
#[cold]
#[inline(never)]
fn must_block_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    players: PlayerSet,
    of_kind: Rules,
) -> Vec<(L::Slot, u32)> {
    (s.battlefield().iter())
        .filter(|&&slot| counts_as_blocker(s, slot, players))
        .filter_map(|&slot| {
            // Those about the creature itself, and one for each group it is in ("Creatures your
            // opponents control block this turn if able").
            let own =
                combat_requirement_count(s, t, slot, combat_rules_on(s, t, slot).common(of_kind));
            let count = u32::try_from(own).expect("fewer requirements than fit in u32")
                + grouped(s, t, slot);
            (count > 0).then_some((slot, count))
        })
        .collect()
}

/// How many requirements to block if able the creature in `slot` has as one of a group.
fn grouped<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u32 {
    if !s.derived(slot).types.contains(Types::CREATURE) {
        return 0;
    }
    groups::count(s, t, slot, RuleKind::BlocksAnyIfAble)
}

/// The attackers and already declared blockers, which are the same for every proposed pick.
#[derive(Clone)]
pub(super) struct BlockBoard<L: Layout> {
    /// The player who declares now.
    player: Seat,
    /// Whose blocks are one declaration: that player, or their team ([`block_team::players`]).
    players: PlayerSet,
    /// The undeclared creatures that cost mana of their own to block with, which no completion
    /// adds ([`paid`]).
    unpaid: Bitboard<L::Slot>,
    /// The attackers that a creature can block only by paying more than this board does, by blocker
    /// ([`paid`]), and every attacker for a creature of a teammate who has declared ([`team`]).
    barred: Vec<(L::Slot, Bitboard<L::Slot>)>,
    /// The creatures that this board pays for, each with the attackers it could not block otherwise. A
    /// stack is listed once for each of its tokens that is paid for: no more of its tokens can
    /// block those.
    paid: Vec<(L::Slot, Bitboard<L::Slot>)>,
    pub(super) attackers: Bitboard<L::Slot>,
    tracked: Vec<(L::Slot, TrackedAttacker)>,
    /// Each requirement of a creature to block one attacker, as (blocker, attacker): the
    /// attacker is always tracked.
    pairs: Vec<BlockPair<L::Slot>>,
    /// Each attacker with a set of blockers, any one of which satisfies the requirement.
    groups: Vec<(L::Slot, Bitboard<L::Slot>)>,
    /// Each creature that must block if able and how many requirements say so, each obeyed once
    /// it blocks anything. Every attacker is tracked while there is one.
    any: Vec<(L::Slot, u32)>,
    plain: Bitboard<L::Slot>,
    declared: Bitboard<L::Slot>,
    limit: u16,
    has_alone_rule: bool,
}

impl<L: Layout> BlockBoard<L> {
    #[cold]
    #[inline(never)]
    /// The board of `player`'s declaration of blockers, which ignores creatures attacking
    /// other players and blockers other players control (see CR 802.4b). Teammates who block together
    /// aren't others: their blocks count as one, and what those who haven't declared could still
    /// block is part of the board.
    ///
    /// While blocking costs mana, no requirement to block counts (see [CR 509.1c]): "If a
    /// creature can't block unless a player pays a cost, that player is not required to pay
    /// that cost, even if blocking with that creature would increase the number of requirements
    /// being obeyed."
    ///
    /// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
    pub(super) fn of(s: &State<L>, t: &GameTable, player: Seat) -> Self {
        let players = block_team::players(s, player);
        let limit = block_limit(s, t, players);
        let must_block = t.rules_of(RuleKind::MustBlock);
        let must_be_blocked = t.rules_of(RuleKind::MustBeBlocked);
        let exactly_one = one_blocker_requirements(t);
        let crowded = crowd_requirements(t).fold(Rules::NONE, |all, (id, _)| all.with(id));
        let filtered = t.rules_of(RuleKind::RequireBlock);
        // A cost of every creature that blocks is one for each player.
        let waived = block_cost::in_force(s, t, player);
        let kinds = if waived {
            Rules::NONE
        } else {
            (must_block.union(must_be_blocked))
                .union(exactly_one.union(crowded))
                .union(filtered)
        };
        let mut board = Self {
            player,
            players,
            unpaid: paid::costing(s, t, players),
            barred: Vec::new(),
            paid: Vec::new(),
            attackers: Bitboard::EMPTY,
            tracked: Vec::new(),
            pairs: Vec::new(),
            groups: Vec::new(),
            any: if waived {
                Vec::new()
            } else {
                must_block_any(s, t, players)
            },
            plain: Bitboard::EMPTY,
            declared: Bitboard::EMPTY,
            limit: u16::from(limit),
            has_alone_rule: !t.rules_of(RuleKind::Alone).is_empty(),
        };
        for &slot in s.battlefield() {
            let object = s.object(slot);
            if object.is_blocking() && counts_as_blocker(s, slot, players) {
                board.declared.insert(slot);
            }
            if is_blockable(object.attack_target()) && counts_against(s, slot, players) {
                board.attackers.insert(slot);
            }
        }
        if !waived {
            board.pairs = block_pairs(s, t, players, board.attackers);
        }
        for &slot in s.battlefield() {
            if !board.attackers.contains(slot) {
                continue;
            }
            let paired = board.pairs.iter().any(|&(_, attacker)| attacker == slot);
            let rules = if kinds.is_empty() {
                Rules::NONE
            } else {
                combat_rules_on(s, t, slot)
            };
            let count = |kind| {
                u32::try_from(combat_requirement_count(s, t, slot, rules.common(kind)))
                    .expect("fewer requirements than fit in u32")
            };
            let mb = count(must_block);
            let mbb = count(must_be_blocked);
            let exactly_one = count(exactly_one);
            let crowds = Crowds::of(s, t, slot, rules.common(crowded));
            let grouped = !rules.common(filtered).is_empty();
            if grouped {
                let groups =
                    crate::continuous::combat_rules::required_blockers(s, t, slot, players, rules);
                board
                    .groups
                    .extend(groups.into_iter().map(|set| (slot, set)));
            }
            let (minimum, maximum) = blocker_counts(s, t, slot);
            if mb != 0
                || mbb != 0
                || exactly_one != 0
                || !crowds.is_empty()
                || minimum > 1
                || maximum != u16::MAX
                || paired
                || grouped
                || !board.any.is_empty()
            {
                board.tracked.push((
                    slot,
                    TrackedAttacker {
                        mb,
                        mbb,
                        exactly_one,
                        crowds,
                        minimum,
                        maximum,
                        already: 0,
                    },
                ));
            } else {
                board.plain.insert(slot);
            }
        }
        board.count_declared(s);
        if players.count() > 1 {
            board.close(s, defenders::done(s));
        }
        board
    }

    /// Counts the declared blockers of each tracked attacker.
    fn count_declared(&mut self, s: &State<L>) {
        for (attacker, data) in &mut self.tracked {
            let blockers = (self.declared).filter(|blocker| s.object(blocker).blocks(*attacker));
            data.already = u16::try_from(s.each_token(blockers).count()).unwrap_or(u16::MAX);
        }
    }

    /// Whether finishing now is legal and obeys the most requirements.
    fn can_finish(&self, s: &State<L>, t: &GameTable, goal: u32) -> bool {
        if s.each_token(self.declared).count() > u64::from(self.limit) {
            return false;
        }
        if self.has_alone_rule {
            let count = s.each_token(self.declared).count();
            if (self.declared).any(|slot| count < u64::from(company_to_block(s, t, slot))) {
                return false;
            }
        }
        if self.has_alone_rule {
            let (mut max_power, mut max_need): (Option<i64>, Option<i64>) = (None, None);
            for &slot in s.battlefield() {
                if !self.declared.contains(slot) {
                    continue;
                }
                let p = s.power(t, slot).to_i64();
                max_power = Some(max_power.map_or(p, |m| m.max(p)));
                if needs_greater_power_to_block(s, t, slot) {
                    max_need = Some(max_need.map_or(p, |m| m.max(p)));
                }
            }
            if max_need.is_some_and(|n| max_power.is_none_or(|m| m <= n)) {
                return false;
            }
            if unless_also::unmet(s, t, self.declared, false) {
                return false;
            }
        }
        let mut obeyed = self.pairs_obeyed(s);
        for &(attacker, set) in &self.groups {
            if set.any(|blocker| s.object(blocker).blocks(attacker)) {
                obeyed += 1;
            }
        }
        for &(blocker, count) in &self.any {
            if self.declared.contains(blocker) {
                obeyed += count;
            }
        }
        for (_, attacker) in &self.tracked {
            if attacker.already != 0 {
                if attacker.already < attacker.minimum || attacker.already > attacker.maximum {
                    return false;
                }
                obeyed += attacker.obeyed(attacker.already);
            }
        }
        obeyed >= goal
    }

    /// How many requirements to block one attacker the blocks declared so far obey.
    fn pairs_obeyed(&self, s: &State<L>) -> u32 {
        let obeyed = (self.pairs.iter())
            .filter(|&&(blocker, attacker)| s.object(blocker).blocks(attacker))
            .count();
        u32::try_from(obeyed).expect("fewer requirements than fit in u32")
    }

    /// The done option and candidate blockers from which a maximal declaration is reachable.
    #[cold]
    #[inline(never)]
    fn options_within(
        &self,
        s: &State<L>,
        t: &GameTable,
        able: Bitboard<L::Slot>,
    ) -> (bool, Bitboard<L::Slot>) {
        let count = s.each_token(self.declared).count();
        if self.tracked.is_empty() && !self.has_alone_rule {
            let able = self.within_limit(s, able);
            let kept = if t.rules_of(RuleKind::BlocksOnly).is_empty() {
                able
            } else {
                able.filter(|blocker| !self.legal_targets(s, t, blocker).is_empty())
            };
            return (count <= u64::from(self.limit), kept);
        }
        let solve = self.completions(s, t);
        let goal = solve(None, None).unwrap_or(0);
        let able = self.within_limit(s, able);
        let kept = able.filter(|blocker| {
            let targets = collapse(s, self.legal_targets(s, t, blocker));
            targets.any(|attacker| {
                solve(Some((blocker, attacker)), Some(goal)).is_some_and(|n| n >= goal)
            })
        });
        let done = if self.players.count() > 1 {
            self.can_be_completed(s, t, goal)
        } else {
            self.can_finish(s, t, goal)
        };
        (done, kept)
    }

    /// The prospective targets for a chosen blocker that reach its best legal completion.
    #[cold]
    #[inline(never)]
    fn targets_within(
        &self,
        s: &State<L>,
        t: &GameTable,
        blocker: L::Slot,
        attackers: Bitboard<L::Slot>,
    ) -> Bitboard<L::Slot> {
        let candidate = Bitboard::single(blocker);
        if !self.within_limit(s, candidate).contains(blocker) {
            return Bitboard::EMPTY;
        }
        if self.tracked.is_empty() && !self.has_alone_rule {
            return attackers;
        }
        let solve = self.completions(s, t);
        let mut best = None;
        let mut kept = Bitboard::EMPTY;
        for &attacker in s
            .battlefield()
            .iter()
            .filter(|&&slot| attackers.contains(slot))
        {
            let Some(score) = solve(Some((blocker, attacker)), None) else {
                continue;
            };
            if best.is_none_or(|n| score > n) {
                best = Some(score);
                kept = Bitboard::EMPTY;
            }
            if best == Some(score) {
                kept.insert(attacker);
            }
        }
        kept
    }

    /// Builds the data that even different proposed blocks can share.
    fn completions<'a>(
        &'a self,
        s: &'a State<L>,
        t: &'a GameTable,
    ) -> impl Fn(Option<BlockPair<L::Slot>>, Option<u32>) -> Option<u32> + 'a {
        let single = SingleAttacker::of(self, s, t);
        move |extra, goal| {
            if let Some(single) = &single {
                single.best(extra)
            } else if self.groups.is_empty() {
                best_block(self, s, t, extra, goal, &self.pairs)
            } else {
                self.best_grouped(s, t, extra, goal)
            }
        }
    }

    /// How many requirements to block `blocker` obeys by blocking anything.
    fn any_required(&self, blocker: L::Slot) -> u32 {
        (self.any.iter())
            .find(|&&(slot, _)| slot == blocker)
            .map_or(0, |&(_, count)| count)
    }

    /// Whether `blocker` can block `attacker` in a completion of this board: one pair of the restrictions
    /// ([`can_block_restricted`]) that costs nothing the board does not pay.
    fn may_block(&self, s: &State<L>, t: &GameTable, blocker: L::Slot, attacker: L::Slot) -> bool {
        can_block_restricted(s, t, blocker, attacker)
            && !(self.barred.iter())
                .any(|(slot, attackers)| *slot == blocker && attackers.contains(attacker))
    }

    fn within_limit(&self, s: &State<L>, able: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        match (s.each_token(self.declared).count()).cmp(&u64::from(self.limit)) {
            std::cmp::Ordering::Less => able,
            std::cmp::Ordering::Equal => able & self.declared,
            std::cmp::Ordering::Greater => Bitboard::EMPTY,
        }
    }

    pub(super) fn legal_targets(
        &self,
        s: &State<L>,
        t: &GameTable,
        blocker: L::Slot,
    ) -> Bitboard<L::Slot> {
        self.attackers.filter(|attacker| {
            !s.object(blocker).blocks(attacker) && can_block_restricted(s, t, blocker, attacker)
        })
    }
}

/// Whether one pair passes both ordinary evasion and the blocker's restrictions
/// (see CR 509.1b). The declaration as a whole may still need more blockers.
#[cold]
#[inline(never)]
fn can_block_restricted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    blocker: L::Slot,
    attacker: L::Slot,
) -> bool {
    can_block(s, t, blocker, attacker) && blocks_only_allows(s, t, blocker, attacker)
}

/// Whether all of `blockers` together could block `attacker` under the restrictions that a
/// declaration of blockers checks, each blocker's own and those on how many block it (see
/// CR 509.1b). No requirement, cost or tapped blocker matters. None of them could always.
#[cold]
#[inline(never)]
pub(crate) fn could_be_blocked_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    blockers: Bitboard<L::Slot>,
) -> bool {
    let (least, most) = blocker_counts(s, t, attacker);
    let count = s.each_token(blockers).count();
    count == 0
        || (u64::from(least)..=u64::from(most)).contains(&count)
            && blockers.all(|blocker| {
                !crate::continuous::rule_change::cant_block(s, t, blocker)
                    && can_block_restricted(s, t, blocker, attacker)
            })
}

/// An attacker with a blocking requirement or a restriction on its number of blockers.
#[derive(Clone)]
struct TrackedAttacker {
    mb: u32,
    mbb: u32,
    /// Its requirements to be blocked by exactly one creature
    /// ([`vellum_card::BlockedBy::ExactlyOneIfAble`]), which a second blocker breaks.
    exactly_one: u32,
    /// Its requirements to be blocked by several creatures or more.
    crowds: Crowds,
    /// The fewest creatures that may block it, if any do.
    minimum: u16,
    /// The most creatures that may block it, `u16::MAX` without a limit.
    maximum: u16,
    already: u16,
}

impl TrackedAttacker {
    /// Whether adding a blocker to it isn't always free: a blocker may be needed to reach its
    /// minimum, refused for passing its maximum, or one more than it requires.
    const fn counted(&self) -> bool {
        self.minimum > 1 || self.maximum != u16::MAX || self.exactly_one != 0
    }

    /// How many of its requirements a declaration obeys in which `blockers` creatures block it.
    fn obeyed(&self, blockers: u16) -> u32 {
        let blocked = if blockers == 0 { 0 } else { self.mbb };
        let alone = if blockers == 1 { self.exactly_one } else { 0 };
        self.mb * u32::from(blockers) + blocked + alone + self.crowds.obeyed(blockers)
    }

    /// How many blockers it takes until one more is of no use to its restrictions and
    /// requirements, but for those that every blocker obeys.
    fn wanted(&self) -> u16 {
        self.minimum.max(self.crowds.most())
    }

    /// How many creatures blocking it a legal declaration keeps, of `possible` that could:
    /// at most its maximum and at least its minimum, or none.
    fn kept(&self, possible: u16) -> Option<u16> {
        let kept = possible.min(self.maximum);
        (kept >= self.minimum).then_some(kept)
    }
}
