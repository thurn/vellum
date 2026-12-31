//! The enumerating reference's model of one declaration of blockers, by a player or by a team whose
//! players block together (see CR 805.10d): the attackers
//! with their requirements and their fewest and most blockers, and each blocker's legal
//! assignments (see [CR 509.1b], see [CR 509.1c]).
//!
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//!
//! Implements: none. Reference enumeration for the declaration of blockers.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use super::MAX_CREATURES_PER_SIDE;
use crate::PlayerSet;
use crate::card::{Keywords, ManaCost, Types};
use crate::combat;
use crate::continuous::combat_rules::block_tolls::BlockPrice;
use crate::continuous::combat_rules::{
    add_checked, block_cost, block_tolls, blocker_bounds, blocking_cost_on, blocking_is_paid_for,
    blocks_only_allows, combat_rules_for, combat_rules_on, crowd_requirements,
    one_blocker_requirements,
};
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AttackTarget, Pending, RuleKind, Rules, State};
use crate::table::GameTable;
use vellum_card::Governed;
use vellum_kernel::Number as _;

/// The players whose blocks are one declaration with those of `defender`: they or their team (see
/// CR 805.10d).
pub(super) fn together<L: Layout>(s: &State<L>, defender: Seat) -> PlayerSet {
    s.players()
        .filter(|player| s.takes_turn_with(player, defender))
}

/// The players who have declared their part.
fn finished<L: Layout>(s: &State<L>) -> PlayerSet {
    if let Pending::DeclareBlockers { done, .. } = *s.pending() {
        done
    } else {
        PlayerSet::NOBODY
    }
}

const MAX_ENUMERATED: usize = 100_000;

pub(super) struct RefAttacker<L: Layout> {
    pub(super) slot: L::Slot,
    mb: usize,
    mbb: usize,
    /// Its requirements to be blocked by exactly one creature.
    exactly_one: usize,
    /// Its requirements to be blocked by some number of creatures or more, by that number.
    crowds: Vec<(usize, usize)>,
    groups: Vec<(crate::bitboard::Bitboard<L::Slot>, bool)>,
    minimum: usize,
    maximum: usize,
    already: usize,
}

/// When in a team's declaration the controller of a creature declares.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Turn {
    /// They have declared, so the creature blocks nothing more.
    Over,
    Now,
    Later,
}

pub(super) struct RefBlocker<L: Layout> {
    pub(super) slot: L::Slot,
    player: Seat,
    pub(super) turn: Turn,
    already_blocking: bool,
    /// How many other creatures must block for it to.
    others_needed: usize,
    needs_greater: bool,
    /// For each creature that it can't block without, the blockers that are one, by number.
    partners: Vec<usize>,
    power: i64,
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
    payers: Vec<Payer>,
    /// What some of the creatures cost beside that.
    charges: Vec<Charge>,
}

/// What each creature that one of the players blocks with costs them.
struct Payer {
    player: Seat,
    /// The most creatures the player can pay to block with, `usize::MAX` while blocking costs
    /// nothing (see [CR 509.1d]).
    ///
    /// [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
    paid_for: usize,
    /// What each creature that blocks costs, whatever it blocks.
    per: ManaCost,
}

impl Payer {
    fn of<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Option<Self> {
        let per = block_cost(s, t, player).ok()?;
        let paid_for = if !blocking_is_paid_for(s, t, player) {
            usize::MAX
        } else if per.is_zero() {
            // Every creature may block for no mana, and none has to.
            usize::MAX - 1
        } else {
            let (mut most, mut total) = (0, ManaCost::NONE);
            while most <= MAX_CREATURES_PER_SIDE {
                total = add_checked(total, per).ok()?;
                let nothing = crate::bitboard::Bitboard::EMPTY;
                // A player who refused to pay for blocks another player chose is proposed cheaper ones.
                if !combat::block_cost::below_refusal(s, total, 0)
                    || !super::combat_payment(s, t, player, total, ManaCost::NONE, nothing)?
                {
                    break;
                }
                most += 1;
            }
            most
        };
        Some(Self {
            player,
            paid_for,
            per,
        })
    }
}

/// A cost that one creature owes if it blocks, or if it blocks some attackers.
struct Charge {
    /// The index of the creature among the blockers.
    blocker: usize,
    /// The attackers it is owed for, as a bitmask.
    attackers: u8,
    price: BlockPrice,
}

/// Whether the player can pay a set of charges with a set of creatures blocking, both given as bitmasks.
type Pays<'a> = &'a dyn Fn(u64, usize) -> bool;

/// More costs than any board the enumeration takes has.
const MAX_CHARGES: usize = 64;

impl<L: Layout> BlockEnv<L> {
    pub(super) fn build(
        s: &State<L>,
        t: &GameTable,
        defender: Seat,
        chosen: Option<L::Slot>,
    ) -> Option<Self> {
        // Only the declaring player's blockers and the creatures attacking them count
        // (see CR 802.4b), or the team's where teams share their turns.
        let defending = together(s, defender);
        let finished = finished(s);
        let mut attackers = Vec::new();
        for &slot in s.battlefield() {
            if matches!(
                s.object(slot).attack_target(),
                None | Some(AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_))
            ) || !(s.defending_player(slot)).is_some_and(|player| defending.contains(player))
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
                crowds: (crowd_requirements(t))
                    .map(|(id, least)| {
                        let only = Rules::NONE.with(id);
                        let times = super::requirements_among(s, t, slot, only, Rules::NONE);
                        (usize::from(least), times)
                    })
                    .collect(),
                groups: crate::continuous::combat_rules::required_blockers(
                    s, t, slot, defending, rules,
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

        let limit = (defending.in_seat_order())
            .flat_map(|player| {
                let rules = combat_rules_for(s, t, player);
                rules.common(t.rules_of(RuleKind::CombatLimit)).iter()
            })
            .filter_map(|id| {
                if let Governed::CombatLimit { blockers, .. } = t.rule(id).what {
                    blockers
                } else {
                    None
                }
            })
            .min()
            .unwrap_or(u8::MAX) as usize;
        let payers = (defending.in_seat_order())
            .map(|player| Payer::of(s, t, player))
            .collect::<Option<Vec<_>>>()?;

        let mut tolls = Vec::new();
        for player in defending.in_seat_order() {
            tolls.extend(block_tolls::owed_by(s, t, player).ok()?);
        }
        let mut charges = Vec::new();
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
            let own = BlockPrice::of_mana(blocking_cost_on(s, t, slot).ok()?);
            let owes = super::parts::owes_to_block(s, t, d.controller, slot);
            let mut pairs = Vec::new();
            for id in combat_rules_on(s, t, slot)
                .common(t.rules_of(RuleKind::BlocksIfAble))
                .iter()
            {
                if t.rule(id).what.blocks_every_attacker() {
                    let only = Rules::NONE.with(id);
                    let times = s.object_rules_each(s.object_ref(slot), only).count();
                    for (a_idx, atk) in attackers.iter().enumerate() {
                        pairs.extend(std::iter::repeat_n((a_idx, o.blocks(atk.slot)), times));
                    }
                    continue;
                }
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
            for a_idx in super::requirements::matching_blocks_of_effects(s, t, slot, &slots) {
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
                let blocker = blockers.len();
                // What is not mana is priced by `payable`, for all the blockers together.
                if owes || !own.is_zero() {
                    charges.push(Charge {
                        blocker,
                        attackers: u8::MAX,
                        price: own,
                    });
                }
                for toll in tolls.iter().filter(|toll| toll.blockers.contains(slot)) {
                    let owed_for = (attackers.iter().enumerate())
                        .filter(|(_, atk)| toll.attackers.contains(atk.slot))
                        .fold(0, |mask, (i, _)| mask | 1 << i);
                    charges.push(Charge {
                        blocker,
                        attackers: owed_for,
                        price: toll.price,
                    });
                }
                blockers.push(RefBlocker {
                    slot,
                    player: d.controller,
                    turn: if d.controller == defender {
                        Turn::Now
                    } else if finished.contains(d.controller) {
                        Turn::Over
                    } else {
                        Turn::Later
                    },
                    already_blocking,
                    others_needed,
                    needs_greater,
                    partners: Vec::new(),
                    power,
                    pairs: pairs.clone(),
                    any,
                    options: options.clone(),
                });
            }
        }
        if total_defending_creatures > MAX_CREATURES_PER_SIDE
            || blockers.len() > MAX_CREATURES_PER_SIDE
        {
            return None;
        }
        if charges.len() > MAX_CHARGES {
            return None;
        }
        let slots: Vec<L::Slot> = blockers.iter().map(|blocker| blocker.slot).collect();
        for (at, blocker) in blockers.iter_mut().enumerate() {
            blocker.partners = super::requirements::partners_among(s, t, &slots, at, false);
        }
        Some(Self {
            attackers,
            blockers,
            limit,
            payers,
            charges,
        })
    }

    /// Each legal declaration that adds to the blocks of `s`, by what it adds, with a block of
    /// `must_add_for` among them if one is given.
    ///
    /// While some creature owes a cost of its own, a declaration is legal if it obeys as many
    /// requirements as any that has no other such creature: no requirement makes the player pay for
    /// one more (see CR 509.1c). That compares whole declarations, so they are enumerated with
    /// nothing declared, and those that keep the blocks of `s` are the answer. So are the declarations of a team,
    /// of which those that add a block by a player who has declared are no answer.
    pub(super) fn maximal(
        &self,
        s: &State<L>,
        t: &GameTable,
        defender: Seat,
        must_add_for: Option<L::Slot>,
    ) -> Option<Vec<Vec<u8>>> {
        let team = self.payers.len() > 1;
        if !team && (self.charges.is_empty() || self.blockers.iter().all(|b| !b.already_blocking)) {
            return self.enumerate(s, t, must_add_for);
        }
        let mut start = s.clone();
        combat::withdraw_blocks(&mut start, together(s, defender));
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
        let additions = (whole.enumerate(&start, t, None)?.into_iter()).filter_map(|blocks| {
            let mut added = Vec::new();
            for (at, (blocker, have)) in self.blockers.iter().zip(&have).enumerate() {
                // The tokens of a stack are listed side by side.
                let before = self.blockers[..at].iter();
                let nth = before.filter(|b| b.slot == blocker.slot).count();
                let same = (whole.blockers.iter().zip(&blocks))
                    .filter(|(b, _)| b.slot == blocker.slot)
                    .nth(nth);
                let all = same.map_or(0, |(_, &all)| all);
                if have & !all != 0
                    || (must_add_for == Some(blocker.slot) && all == *have)
                    || (blocker.turn == Turn::Over && all != *have)
                {
                    return None;
                }
                added.push(all & !have);
            }
            Some(added)
        });
        Some(additions.collect())
    }

    /// Whether each player can pay the charges marked in `owed` for their own creatures, with the creatures
    /// marked in `blocking` blocking. `None` if that can't be said.
    fn payable(&self, s: &State<L>, t: &GameTable, owed: u64, blocking: usize) -> Option<bool> {
        for payer in &self.payers {
            if !self.payable_by(s, t, payer, owed, blocking)? {
                return Some(false);
            }
        }
        Some(true)
    }

    fn payable_by(
        &self,
        s: &State<L>,
        t: &GameTable,
        payer: &Payer,
        owed: u64,
        blocking: usize,
    ) -> Option<bool> {
        let defender = payer.player;
        let chosen: Vec<L::Slot> = (self.blockers.iter().enumerate())
            .filter(|&(i, b)| blocking & (1 << i) != 0 && b.player == defender)
            .map(|(_, b)| b.slot)
            .collect();
        let mut total = BlockPrice::NONE;
        for _ in &chosen {
            total = total.plus(BlockPrice::of_mana(payer.per)).ok()?;
        }
        for (i, charge) in self.charges.iter().enumerate() {
            if owed & (1 << i) != 0 && self.blockers[charge.blocker].player == defender {
                total = total.plus(charge.price).ok()?;
            }
        }
        if !total.is_zero() && !combat::block_cost::below_refusal(s, total.mana, total.life.into())
        {
            return Some(false);
        }
        let life = ManaCost::generic(u8::try_from(total.life).ok()?);
        super::parts::payable_with(s, t, (defender, true), &chosen, &mut |tapped| {
            if total.is_zero() {
                return Some(true);
            }
            super::combat_payment(s, t, defender, total.mana, life, tapped)
        })
    }

    fn enumerate(
        &self,
        s: &State<L>,
        t: &GameTable,
        must_add_for: Option<L::Slot>,
    ) -> Option<Vec<Vec<u8>>> {
        let asked: RefCell<BTreeMap<(u64, usize), bool>> = RefCell::default();
        let known = Cell::new(true);
        let pays = |owed, blocking| {
            if let Some(&pays) = asked.borrow().get(&(owed, blocking)) {
                return pays;
            }
            let pays = self.payable(s, t, owed, blocking);
            known.set(known.get() && pays.is_some());
            let pays = pays.unwrap_or(false);
            asked.borrow_mut().insert((owed, blocking), pays);
            pays
        };
        let found = self.enumerate_paying(must_add_for, &pays)?;
        known.get().then_some(found)
    }

    fn enumerate_paying(
        &self,
        must_add_for: Option<L::Slot>,
        pays: Pays<'_>,
    ) -> Option<Vec<Vec<u8>>> {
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
        if self.charges.is_empty() {
            let mut best: Option<usize> = None;
            self.recurse(
                0,
                must_idx,
                &mut current,
                pays,
                &mut |current, _, obeyed| {
                    if Some(obeyed) > best {
                        best = Some(obeyed);
                        maximal.clear();
                    }
                    if Some(obeyed) == best {
                        maximal.push(current.to_vec());
                    }
                },
            );
            return Some(maximal);
        }
        // "That player is not required to pay that cost, even if blocking with that creature would
        // increase the number of requirements being obeyed" (see CR 509.1c): a declaration is
        // measured against those that pay for no creature it doesn't pay for.
        let mut most: BTreeMap<u64, usize> = BTreeMap::new();
        self.recurse(0, None, &mut current, pays, &mut |_, paid, obeyed| {
            let most = most.entry(paid).or_default();
            *most = obeyed.max(*most);
        });
        self.recurse(
            0,
            must_idx,
            &mut current,
            pays,
            &mut |current, paid, obeyed| {
                if (most.iter()).all(|(&other, &n)| other & !paid != 0 || n <= obeyed) {
                    maximal.push(current.to_vec());
                }
            },
        );
        Some(maximal)
    }

    /// Calls `visit` with each legal declaration, the set of the charges it owes
    /// and how many requirements it obeys.
    fn recurse(
        &self,
        idx: usize,
        must_idx: Option<usize>,
        current: &mut [u8],
        pays: Pays<'_>,
        visit: &mut dyn FnMut(&[u8], u64, usize),
    ) {
        if idx == self.blockers.len() {
            if let Some((paid, obeyed)) = self.score(current, pays) {
                visit(current, paid, obeyed);
            }
            return;
        }
        for &mask in &self.blockers[idx].options {
            if must_idx == Some(idx) && mask == 0 {
                continue;
            }
            current[idx] = mask;
            self.recurse(idx + 1, must_idx, current, pays, visit);
        }
    }

    /// Whether a blocker marked in `blocking` can't block without a creature that is not one of them
    /// (see CR 509.1b).
    fn lacks_partner(&self, blocking: usize) -> bool {
        (self.blockers.iter().enumerate())
            .filter(|&(at, _)| blocking & (1 << at) != 0)
            .any(|(_, blocker)| blocker.partners.iter().any(|others| others & blocking == 0))
    }

    /// The charges that `current` owes and the requirements it obeys. `None` if it
    /// is illegal.
    fn score(&self, current: &[u8], pays: Pays<'_>) -> Option<(u64, usize)> {
        let (mut total_blockers, mut blocking) = (0usize, 0usize);
        let mut others_needed = 0;
        let (mut max_power, mut max_need): (Option<i64>, Option<i64>) = (None, None);
        for (i, b) in self.blockers.iter().enumerate() {
            if b.already_blocking || current[i] != 0 {
                total_blockers += 1;
                blocking |= 1 << i;
                others_needed = others_needed.max(b.others_needed);
                max_power = Some(max_power.map_or(b.power, |m| m.max(b.power)));
                if b.needs_greater {
                    max_need = Some(max_need.map_or(b.power, |m| m.max(b.power)));
                }
            }
        }
        let unpaid_for = |payer: &Payer| {
            let theirs = |(i, b): (usize, &RefBlocker<L>)| {
                blocking & (1 << i) != 0 && b.player == payer.player
            };
            self.blockers
                .iter()
                .enumerate()
                .filter(|&b| theirs(b))
                .count()
                > payer.paid_for
        };
        if total_blockers > self.limit
            || self.payers.iter().any(unpaid_for)
            || self.lacks_partner(blocking)
            || (total_blockers > 0 && others_needed > total_blockers - 1)
            || max_need.is_some_and(|n| max_power.is_none_or(|m| m <= n))
        {
            return None;
        }
        let paid = (self.charges.iter().enumerate())
            .filter(|(_, charge)| current[charge.blocker] & charge.attackers != 0)
            .fold(0, |paid, (i, _)| paid | 1 << i);
        if !self.charges.is_empty() && !pays(paid, blocking) {
            return None;
        }
        // "That player is not required to pay that cost" (see CR 509.1c), so while blocking
        // costs something no requirement counts.
        let required = self.payers.iter().any(|payer| payer.paid_for == usize::MAX);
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
            for &(least, times) in &atk.crowds {
                if count >= least {
                    obeyed += times;
                }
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
