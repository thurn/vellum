//! The enumerating reference's model of one player's declaration of blockers: the attackers
//! with their requirements and their fewest and most blockers, and each blocker's legal
//! assignments (see [CR 509.1b], see [CR 509.1c]).
//!
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//!
//! Implements: none. Reference enumeration for the declaration of blockers.

use super::MAX_CREATURES_PER_SIDE;
use crate::card::{Keywords, ManaCost, Types};
use crate::combat;
use crate::continuous::combat_rules::{
    add_checked, block_cost, blocker_bounds, blocks_only_allows, combat_cost_on, combat_rules_for,
    combat_rules_on, one_blocker_requirements,
};
use crate::continuous::rule_change;
use crate::layout::Layout;
use crate::state::{AttackTarget, Pending, RuleKind, Rules, State};
use crate::table::GameTable;
use vellum_card::Governed;
use vellum_kernel::Number as _;

const MAX_ENUMERATED: usize = 100_000;

pub(super) struct RefAttacker<L: Layout> {
    pub(super) slot: L::Slot,
    mb: usize,
    mbb: usize,
    /// Its requirements to be blocked by exactly one creature.
    exactly_one: usize,
    groups: Vec<(crate::bitboard::Bitboard<L::Slot>, bool)>,
    minimum: usize,
    maximum: usize,
    already: usize,
}

pub(super) struct RefBlocker<L: Layout> {
    pub(super) slot: L::Slot,
    already_blocking: bool,
    /// How many other creatures must block for it to.
    others_needed: usize,
    needs_greater: bool,
    power: i64,
    /// Its requirements to block one attacker: the attacker's index, and whether it already
    /// blocks that attacker.
    pairs: Vec<(usize, bool)>,
    /// Its requirements to block, whatever it blocks.
    any: usize,
    /// What blocking with this creature costs of its own ([`RuleKind::CombatCostOn`]).
    cost: ManaCost,
    /// Legal bitmasks of *additional* attackers this blocker can be assigned to.
    pub(super) options: Vec<u8>,
}

pub(super) struct BlockEnv<L: Layout> {
    pub(super) attackers: Vec<RefAttacker<L>>,
    pub(super) blockers: Vec<RefBlocker<L>>,
    limit: usize,
    /// The most creatures the player can pay to block with, `usize::MAX` while blocking costs
    /// nothing (see [CR 509.1d]).
    ///
    /// [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
    paid_for: usize,
    /// While some blocker has a cost of its own, whether each set of `blockers` can be paid for.
    payable: Option<Vec<bool>>,
}

impl<L: Layout> BlockEnv<L> {
    #[allow(clippy::too_many_lines)]
    pub(super) fn build(
        s: &State<L>,
        t: &GameTable,
        defender: crate::ids::Seat,
        chosen: Option<L::Slot>,
    ) -> Option<Self> {
        // Only the declaring player's blockers and the creatures attacking them count
        // (see CR 802.4b).
        let defending = crate::PlayerSet::only(defender);
        let mut attackers = Vec::new();
        for &slot in s.battlefield() {
            if matches!(
                s.object(slot).attack_target(),
                None | Some(AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_))
            ) || s.defending_player(slot) != Some(defender)
            {
                continue;
            }
            let rules = combat_rules_on(s, t, slot);
            // "Can't be blocked except by N or more creatures" and "by more than N creatures",
            // with menace's two (see CR 702.111b).
            let (least, most) = blocker_bounds(s, t, slot);
            let menace = if s.derived(slot).keywords.contains(Keywords::MENACE) {
                2
            } else {
                1
            };
            let already = s
                .battlefield()
                .iter()
                .filter(|&&b| s.object(b).blocks(slot))
                .count();
            attackers.push(RefAttacker {
                slot,
                mb: super::creature_requirements(s, t, slot, RuleKind::MustBlock),
                mbb: super::creature_requirements(s, t, slot, RuleKind::MustBeBlocked),
                exactly_one: super::requirements_among(
                    s,
                    t,
                    slot,
                    one_blocker_requirements(t),
                    Rules::NONE,
                ),
                groups: crate::continuous::combat_rules::required_blockers(
                    s, t, slot, defender, rules,
                )
                .into_iter()
                .map(|set| (set, set.any(|b| s.object(b).blocks(slot))))
                .collect(),
                minimum: usize::from(least).max(menace),
                maximum: usize::from(most),
                already,
            });
        }
        if attackers.len() > MAX_CREATURES_PER_SIDE {
            return None;
        }

        let limit = combat_rules_for(s, t, defender)
            .common(t.rules_of(RuleKind::CombatLimit))
            .iter()
            .filter_map(|id| {
                if let Governed::CombatLimit { blockers, .. } = t.rule(id).what {
                    blockers
                } else {
                    None
                }
            })
            .min()
            .unwrap_or(u8::MAX) as usize;
        // A player who refused to pay for blocks another player chose is proposed fewer.
        let limit = if let Pending::DeclareBlockers { most, .. } = *s.pending() {
            limit.min(usize::from(most))
        } else {
            limit
        };

        let per = block_cost(s, t, defender).ok()?;
        let paid_for = if per.is_zero() {
            usize::MAX
        } else {
            let (mut most, mut total) = (0, ManaCost::NONE);
            while most <= MAX_CREATURES_PER_SIDE {
                total = add_checked(total, per).ok()?;
                let nothing = crate::bitboard::Bitboard::EMPTY;
                if !super::combat_payment(s, t, defender, total, ManaCost::NONE, nothing)? {
                    break;
                }
                most += 1;
            }
            most
        };

        let mut blockers = Vec::new();
        let mut total_defending_creatures = 0usize;
        let multiple = rule_change::multiple_blocks_possible(t);
        // Each token of a stack of like ones is a creature of its own, and can block beside the
        // others: as many are listed as the enumeration could tell apart.
        let copies = |slot| {
            usize::try_from(s.multiplicity(slot)).map_or(MAX_CREATURES_PER_SIDE + 1, |n| {
                n.min(MAX_CREATURES_PER_SIDE + 1)
            })
        };
        for (slot, d) in s.permanents_with_derived() {
            let o = s.object(slot);
            if defending.contains(d.controller) && d.types.contains(Types::CREATURE) {
                total_defending_creatures += copies(slot);
            }
            let already_blocking = o.is_blocking();
            if !defending.contains(d.controller)
                || (!already_blocking
                    && (!d.types.contains(Types::CREATURE)
                        || crate::combat::tapped_bars_block(s, t, slot)
                        || rule_change::cant_block(s, t, slot)))
            {
                continue;
            }
            let others_needed = super::requirements::others_needed(s, t, slot, false);
            let needs_greater = combat_rules_on(s, t, slot)
                .common(t.rules_of(RuleKind::Alone))
                .iter()
                .any(|id| {
                    matches!(
                        t.rule(id).what,
                        Governed::UnlessGreaterPower { block: true, .. }
                    )
                });
            let power = s.power(t, slot).to_i64();
            let more = if multiple {
                rule_change::more_blocks(s, t, slot)
            } else {
                0
            };
            let first = !already_blocking || chosen == Some(slot);
            let left = more.max(usize::from(first));
            let can_add = !crate::combat::tapped_bars_block(s, t, slot)
                && !rule_change::cant_block(s, t, slot)
                && left > 0;
            let mut legal_mask = 0u8;
            if can_add {
                for (a_idx, atk) in attackers.iter().enumerate() {
                    if !o.blocks(atk.slot)
                        && combat::can_block(s, t, slot, atk.slot)
                        && blocks_only_allows(s, t, slot, atk.slot)
                    {
                        legal_mask |= 1 << a_idx;
                    }
                }
            }
            let cost = combat_cost_on(s, t, slot).ok()?;
            let mut pairs = Vec::new();
            for id in combat_rules_on(s, t, slot)
                .common(t.rules_of(RuleKind::BlocksIfAble))
                .iter()
            {
                for partner in s.rule_partners(s.object_ref(slot), id) {
                    if let Some(a_idx) = (attackers.iter())
                        .position(|atk| s.is_current(partner) && atk.slot == partner.slot)
                    {
                        pairs.push((a_idx, o.blocks(partner.slot)));
                    }
                }
            }
            let slots: Vec<L::Slot> = attackers.iter().map(|atk| atk.slot).collect();
            for a_idx in super::requirements::matching_blocks(s, t, slot, &slots) {
                pairs.push((a_idx, o.blocks(slots[a_idx])));
            }
            let any = super::creature_requirements(s, t, slot, RuleKind::BlocksAnyIfAble);
            let mut options = vec![0u8];
            for mask in 1u8..(1u8 << attackers.len()) {
                if (mask & !legal_mask) == 0 && mask.count_ones() as usize <= left {
                    options.push(mask);
                }
            }
            for _ in 0..copies(slot) {
                blockers.push(RefBlocker {
                    slot,
                    already_blocking,
                    others_needed,
                    needs_greater,
                    power,
                    pairs: pairs.clone(),
                    any,
                    cost,
                    options: options.clone(),
                });
            }
        }
        if total_defending_creatures > MAX_CREATURES_PER_SIDE
            || blockers.len() > MAX_CREATURES_PER_SIDE
        {
            return None;
        }
        let payable = if blockers.iter().any(|b| !b.cost.is_zero()) {
            let count = 1usize << blockers.len();
            let mut masks = Vec::with_capacity(count);
            for subset in 0..count {
                let mut total = ManaCost::NONE;
                for (i, b) in blockers.iter().enumerate() {
                    if (subset & (1 << i)) != 0 {
                        total = add_checked(total, per).ok()?;
                        total = add_checked(total, b.cost).ok()?;
                    }
                }
                let ok = total.is_zero()
                    || super::combat_payment(
                        s,
                        t,
                        defender,
                        total,
                        ManaCost::NONE,
                        crate::bitboard::Bitboard::EMPTY,
                    )?;
                masks.push(ok);
            }
            Some(masks)
        } else {
            None
        };
        Some(Self {
            attackers,
            blockers,
            limit,
            paid_for,
            payable,
        })
    }

    /// Each legal declaration that adds to the blocks of `s`, by what it adds, with a block of
    /// `must_add_for` among them if one is given.
    ///
    /// While some creature owes a cost of its own, a declaration is legal if it obeys as many
    /// requirements as any that has no other such creature: no requirement makes the player pay for
    /// one more (see CR 509.1c). That compares whole declarations, so they are enumerated with
    /// nothing declared, and those that keep the blocks of `s` are the answer.
    pub(super) fn maximal(
        &self,
        s: &State<L>,
        t: &GameTable,
        defender: crate::ids::Seat,
        must_add_for: Option<L::Slot>,
    ) -> Option<Vec<Vec<u8>>> {
        if self.payable.is_none() || self.blockers.iter().all(|b| !b.already_blocking) {
            return self.enumerate(must_add_for);
        }
        let mut start = s.clone();
        combat::withdraw_blocks(&mut start, defender);
        crate::continuous::layers::refresh(
            &mut start,
            t,
            &mut crate::replacement::event::Sink::default(),
        )
        .ok()?;
        let whole = Self::build(&start, t, defender, None)?;
        let have: Vec<u8> = (self.blockers.iter())
            .map(|b| {
                (self.attackers.iter().enumerate())
                    .filter(|(_, atk)| s.object(b.slot).blocks(atk.slot))
                    .fold(0, |mask, (i, _)| mask | 1 << i)
            })
            .collect();
        let additions = whole.enumerate(None)?.into_iter().filter_map(|blocks| {
            let mut added = Vec::new();
            for (blocker, have) in self.blockers.iter().zip(&have) {
                let at = whole.blockers.iter().position(|b| b.slot == blocker.slot);
                let all = at.map_or(0, |at| blocks[at]);
                if have & !all != 0 || (must_add_for == Some(blocker.slot) && all == *have) {
                    return None;
                }
                added.push(all & !have);
            }
            Some(added)
        });
        Some(additions.collect())
    }

    fn enumerate(&self, must_add_for: Option<L::Slot>) -> Option<Vec<Vec<u8>>> {
        let mut total_combos = 1usize;
        for b in &self.blockers {
            // Combination budget for the debug enumerator; saturating triggers the cap below.
            total_combos = total_combos.saturating_mul(b.options.len());
            if total_combos > MAX_ENUMERATED {
                return None;
            }
        }
        let must_idx =
            must_add_for.and_then(|slot| self.blockers.iter().position(|b| b.slot == slot));
        let mut current = vec![0u8; self.blockers.len()];
        let mut maximal: Vec<Vec<u8>> = Vec::new();
        if self.payable.is_none() {
            let mut best: Option<usize> = None;
            self.recurse(0, must_idx, &mut current, &mut |current, _, obeyed| {
                if Some(obeyed) > best {
                    best = Some(obeyed);
                    maximal.clear();
                }
                if Some(obeyed) == best {
                    maximal.push(current.to_vec());
                }
            });
            return Some(maximal);
        }
        // "That player is not required to pay that cost, even if blocking with that creature would
        // increase the number of requirements being obeyed" (see CR 509.1c): a declaration is
        // measured against those that pay for no creature it doesn't pay for.
        let mut most: Vec<Option<usize>> = vec![None; 1 << self.blockers.len()];
        self.recurse(0, None, &mut current, &mut |_, paid, obeyed| {
            most[paid] = most[paid].max(Some(obeyed));
        });
        self.recurse(0, must_idx, &mut current, &mut |current, paid, obeyed| {
            let dearer = |other: usize| other & !paid != 0;
            if (most.iter().enumerate()).all(|(other, &n)| dearer(other) || n <= Some(obeyed)) {
                maximal.push(current.to_vec());
            }
        });
        Some(maximal)
    }

    /// Calls `visit` with each legal declaration, the set of its blockers with a cost of their own
    /// and how many requirements it obeys.
    fn recurse(
        &self,
        idx: usize,
        must_idx: Option<usize>,
        current: &mut [u8],
        visit: &mut dyn FnMut(&[u8], usize, usize),
    ) {
        if idx == self.blockers.len() {
            if let Some((paid, obeyed)) = self.score(current) {
                visit(current, paid, obeyed);
            }
            return;
        }
        for &mask in &self.blockers[idx].options {
            if must_idx == Some(idx) && mask == 0 {
                continue;
            }
            current[idx] = mask;
            self.recurse(idx + 1, must_idx, current, visit);
        }
    }

    /// The blockers of `current` with a cost of their own and the requirements it obeys. `None` if it
    /// is illegal.
    fn score(&self, current: &[u8]) -> Option<(usize, usize)> {
        let mut total_blockers = 0usize;
        let (mut blocker_mask, mut paid) = (0usize, 0usize);
        let mut others_needed = 0;
        let (mut max_power, mut max_need): (Option<i64>, Option<i64>) = (None, None);
        for (i, b) in self.blockers.iter().enumerate() {
            if b.already_blocking || current[i] != 0 {
                total_blockers += 1;
                blocker_mask |= 1 << i;
                paid |= usize::from(!b.cost.is_zero()) << i;
                others_needed = others_needed.max(b.others_needed);
                max_power = Some(max_power.map_or(b.power, |m| m.max(b.power)));
                if b.needs_greater {
                    max_need = Some(max_need.map_or(b.power, |m| m.max(b.power)));
                }
            }
        }
        if total_blockers > self.limit.min(self.paid_for)
            || (total_blockers > 0 && others_needed > total_blockers - 1)
            || max_need.is_some_and(|n| max_power.is_none_or(|m| m <= n))
        {
            return None;
        }
        if let Some(payable) = &self.payable
            && !payable[blocker_mask]
        {
            return None;
        }
        // "That player is not required to pay that cost" (see CR 509.1c), so while blocking
        // costs something no requirement counts.
        let required = self.paid_for == usize::MAX;
        let mut obeyed = 0usize;
        for (b, mask) in self.blockers.iter().zip(current) {
            if b.already_blocking || *mask != 0 {
                obeyed += b.any;
            }
            obeyed += (b.pairs.iter())
                .filter(|&&(a_idx, already)| already || (mask & (1 << a_idx)) != 0)
                .count();
        }
        for (a_idx, atk) in self.attackers.iter().enumerate() {
            let added = current
                .iter()
                .filter(|&&mask| (mask & (1 << a_idx)) != 0)
                .count();
            let count = atk.already + added;
            if count > 0 && (count < atk.minimum || count > atk.maximum) {
                return None;
            }
            obeyed += atk.mb * count;
            if count == 1 {
                obeyed += atk.exactly_one;
            }
            if count >= 1 {
                obeyed += atk.mbb;
                // Each set counts once, irrespective of how many of its members block.
                for &(set, already) in &atk.groups {
                    if already
                        || self
                            .blockers
                            .iter()
                            .zip(current)
                            .any(|(b, mask)| set.contains(b.slot) && mask & (1 << a_idx) != 0)
                    {
                        obeyed += 1;
                    }
                }
            }
        }
        if !required {
            obeyed = 0;
        }
        Some((paid, obeyed))
    }
}
