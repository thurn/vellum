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
    add_checked, block_cost, blocker_bounds, blocks_only_allows, combat_rules_for, combat_rules_on,
};
use crate::continuous::rule_change;
use crate::layout::Layout;
use crate::state::{AttackTarget, Pending, RuleKind, State};
use crate::table::GameTable;
use vellum_card::Governed;

const MAX_ENUMERATED: usize = 100_000;

pub(super) struct RefAttacker<L: Layout> {
    pub(super) slot: L::Slot,
    mb: usize,
    mbb: usize,
    groups: Vec<(crate::bitboard::Bitboard<L::Slot>, bool)>,
    minimum: usize,
    maximum: usize,
    already: usize,
}

pub(super) struct RefBlocker<L: Layout> {
    pub(super) slot: L::Slot,
    already_blocking: bool,
    alone: bool,
    /// Its requirements to block one attacker: the attacker's index, and whether it already
    /// blocks that attacker.
    pairs: Vec<(usize, bool)>,
    /// Its requirements to block, whatever it blocks.
    any: usize,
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
        let must_block = t.rules_of(RuleKind::MustBlock);
        let must_be_blocked = t.rules_of(RuleKind::MustBeBlocked);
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
                mb: rules.common(must_block).iter().count(),
                mbb: rules.common(must_be_blocked).iter().count(),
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
                if !super::combat_payment(s, t, defender, total, nothing)? {
                    break;
                }
                most += 1;
            }
            most
        };

        let mut blockers = Vec::new();
        let mut total_defending_creatures = 0usize;
        let multiple = rule_change::multiple_blocks_possible(t);
        for (slot, d) in s.permanents_with_derived() {
            let o = s.object(slot);
            if defending.contains(d.controller) && d.types.contains(Types::CREATURE) {
                total_defending_creatures += 1;
            }
            let already_blocking = o.is_blocking();
            if !defending.contains(d.controller)
                || (!already_blocking
                    && (!d.types.contains(Types::CREATURE)
                        || o.is_tapped()
                        || rule_change::cant_block(s, t, slot)))
            {
                continue;
            }
            let alone = combat_rules_on(s, t, slot)
                .common(t.rules_of(RuleKind::Alone))
                .iter()
                .any(|id| matches!(t.rule(id).what, Governed::Alone { block: true, .. }));
            let more = if multiple {
                rule_change::more_blocks(s, t, slot)
            } else {
                0
            };
            let first = !already_blocking || chosen == Some(slot);
            let left = more.max(usize::from(first));
            let can_add = !o.is_tapped() && !rule_change::cant_block(s, t, slot) && left > 0;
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
            let any = combat_rules_on(s, t, slot)
                .common(t.rules_of(RuleKind::BlocksAnyIfAble))
                .iter()
                .count()
                + rule_change::groups::count(s, t, slot, RuleKind::BlocksAnyIfAble) as usize;
            let mut options = vec![0u8];
            for mask in 1u8..(1u8 << attackers.len()) {
                if (mask & !legal_mask) == 0 && mask.count_ones() as usize <= left {
                    options.push(mask);
                }
            }
            blockers.push(RefBlocker {
                slot,
                already_blocking,
                alone,
                pairs,
                any,
                options,
            });
        }
        if total_defending_creatures > MAX_CREATURES_PER_SIDE {
            return None;
        }
        Some(Self {
            attackers,
            blockers,
            limit,
            paid_for,
        })
    }

    pub(super) fn enumerate(&self, must_add_for: Option<L::Slot>) -> Option<Vec<Vec<u8>>> {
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
        let mut best: Option<usize> = None;
        let mut maximal: Vec<Vec<u8>> = Vec::new();
        self.recurse(0, must_idx, &mut current, &mut best, &mut maximal);
        Some(maximal)
    }

    fn recurse(
        &self,
        idx: usize,
        must_idx: Option<usize>,
        current: &mut [u8],
        best: &mut Option<usize>,
        maximal: &mut Vec<Vec<u8>>,
    ) {
        if idx == self.blockers.len() {
            self.score(current, best, maximal);
            return;
        }
        for &mask in &self.blockers[idx].options {
            if must_idx == Some(idx) && mask == 0 {
                continue;
            }
            current[idx] = mask;
            self.recurse(idx + 1, must_idx, current, best, maximal);
        }
    }

    fn score(&self, current: &[u8], best: &mut Option<usize>, maximal: &mut Vec<Vec<u8>>) {
        let mut total_blockers = 0usize;
        let mut sole_alone = false;
        for (i, b) in self.blockers.iter().enumerate() {
            if b.already_blocking || current[i] != 0 {
                total_blockers += 1;
                if total_blockers == 1 {
                    sole_alone = b.alone;
                }
            }
        }
        if total_blockers > self.limit.min(self.paid_for) || (total_blockers == 1 && sole_alone) {
            return;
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
                return;
            }
            obeyed += atk.mb * count;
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
        match *best {
            None => {
                *best = Some(obeyed);
                maximal.clear();
                maximal.push(current.to_vec());
            }
            Some(b) if obeyed > b => {
                *best = Some(obeyed);
                maximal.clear();
                maximal.push(current.to_vec());
            }
            Some(b) if obeyed == b => {
                maximal.push(current.to_vec());
            }
            _ => {}
        }
    }
}
