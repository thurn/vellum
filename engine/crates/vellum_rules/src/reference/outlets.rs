//! The reference for payments with outlets: mana abilities whose cost sacrifices or taps a
//! permanent their controller chooses. Every order of every mana ability the player could
//! activate, outlets included, each taking any permanent its cost accepts, is tried on a
//! simulated board of the player's permanents, each untapped, tapped or gone, and the cost is
//! matched against the pool as [`super::reference_pays`] matches it (see [CR 605.3a]): "A
//! player may activate an activated mana ability ... whenever they are casting a spell or
//! activating an ability that requires a mana payment". It reads each cost off the cards and
//! shares no code with the engine's outlet search (`mana::rich`'s outlets).
//!
//! Implements: none. Checks payability with outlets by brute force.
//!
//! [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a

use std::collections::BTreeSet;

use vellum_card::CounterKind;

use crate::bitboard::Bitboard;
use crate::card::{
    Ability, AbilityKind, Chosen, CostAction, CostPart, Keywords, ManaCost, Timing, Types,
};
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::mana::Paying;
use crate::state::{State, Zone};
use crate::table::{Capability, GameTable, is_hand_mana, removed_counter};

use super::sequences::{
    Activation, ReferenceChanges, activation_on, changed_activation, intrinsic_activations,
    live_mana_changes, payments,
};
use super::{UNITS, controls, reference_pays, spendable};
use uses::Uses;

mod uses;

/// The most permanents of the player's the brute force simulates: past it, it says nothing.
const MOST_PERMANENTS: usize = 10;
/// The most positions it visits before it gives up and says nothing.
const MOST_POSITIONS: usize = 200_000;

/// Whether `a` is a mana ability whose cost chooses a permanent to pay it: read off its cost,
/// as the engine's own test of an outlet is not used here.
pub(super) fn is_outlet(a: &Ability) -> bool {
    a.kind() == AbilityKind::Mana
        && (a.cost().parts().iter()).any(|part| matches!(part, CostPart::Chosen(..)))
}

/// An outlet as its cost reads: whether it taps its own permanent, what it does to the one
/// chosen and which permanents it accepts, and what it adds.
struct OutletCost {
    taps_itself: bool,
    action: CostAction,
    chosen: Chosen,
    words: crate::card::Words,
    makes: Vec<Vec<u8>>,
}

/// One non-outlet mana ability on a permanent in the brute-force search.
struct OwnAbility {
    activation: Activation,
    taps: bool,
    /// Whether its cost has {Q}, which only a tapped permanent pays and which leaves it
    /// untapped (see [CR 107.6]): "A permanent that's already untapped can't be untapped
    /// again to pay the cost."
    ///
    /// [CR 107.6]: https://yawgatog.com/resources/magic-rules/#R1076
    untaps: bool,
    sacrifices: bool,
    /// Index into the search's counts when the cost removes a counter from this permanent, or
    /// when an activation limit allows the ability only once.
    removes: Option<usize>,
}

/// One of the player's permanents: whether its {T} abilities may be activated, its non-outlet
/// mana abilities, and its outlets.
struct Permanent<L: Layout> {
    slot: L::Slot,
    can_tap: bool,
    own_mana: Vec<OwnAbility>,
    outlets: Vec<OutletCost>,
}

/// Whether some outlet `player` controls could take a permanent: whether
/// [`reference_outlets`] is the reference for their payments.
pub(crate) fn controls_outlet<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    s.battlefield().iter().any(|&slot| {
        s.controller(slot) == player && s.abilities(t, slot).any(|(_, a)| is_outlet(a))
    })
}

/// The player's permanents and tracked counter counts read from a board.
struct Board<L: Layout> {
    permanents: Vec<Permanent<L>>,
    counters: Vec<u8>,
    counter_owners: Vec<(usize, Uses)>,
}

/// Collects the player's permanents and their counter counts from `s`.
fn collect_permanents<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: Paying<L>,
) -> Option<Board<L>> {
    let mut permanents: Vec<Permanent<L>> = Vec::new();
    let mut counters: Vec<u8> = Vec::new();
    let mut counter_owners: Vec<(usize, Uses)> = Vec::new();
    for &slot in s.battlefield() {
        if s.controller(slot) != player || super::payment::mana_locked(s, t, player, slot) {
            continue;
        }
        // The search taps and sacrifices permanents one slot at a time, so a stack of
        // identical tokens, one slot standing for several permanents, is more than it reads.
        if s.multiplicity(slot) > 1 {
            return None;
        }
        let owner = permanents.len();
        permanents.push(permanent(
            s,
            t,
            player,
            paying,
            slot,
            owner,
            &mut counters,
            &mut counter_owners,
        )?);
    }
    if permanents.len() > MOST_PERMANENTS {
        return None;
    }
    Some(Board {
        permanents,
        counters,
        counter_owners,
    })
}

/// Whether `player` can pay `cost` (X announced) for what `paying` is for by activating any of
/// their mana abilities, outlets included, in any order. `None` where the board is more than
/// the brute force tries, or has an outlet or a mana ability it does not read.
pub fn reference_outlets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
    paying: Paying<L>,
) -> Option<bool> {
    let board = collect_permanents(s, t, player, paying)?;
    let pool = pool_units(s, t, player, Bitboard::EMPTY)?;
    let status: Vec<u8> = (board.permanents.iter())
        .map(|p| u8::from(s.object(p.slot).is_tapped()))
        .collect();
    let mut search = Brute {
        s,
        t,
        player,
        cost,
        permanents: &board.permanents,
        counter_owners: &board.counter_owners,
        strict_untap: true,
        target: None,
        seen: BTreeSet::new(),
    };
    search.search(&status, &board.counters, pool, Vec::new())
}

/// Whether `after` is a legal end state (permanent states, counter counts, and remaining mana
/// pool) of paying `cost` (X announced) for `paying` from `before` by activating some sequence
/// of `player`'s mana abilities, outlets included (see [CR 605.3a], see [CR 106.4]).
///
/// Unlike [`reference_outlets`], which mirrors the payability planner's settled limitation
/// against tapping and untapping the same permanent in one payment (see
/// `crate::mana::sources::can_untap`), this checks legal sequences under the rules: a permanent
/// tapped during the payment may untap with `{Q}` and vice versa.
///
/// Returns `None` where `before` exceeds the brute force's bounds or has a mana ability it does
/// not read.
///
/// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
/// [CR 106.4]: https://yawgatog.com/resources/magic-rules/#R1064
pub fn reference_outlet_outcome<L: Layout>(
    before: &State<L>,
    after: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
    paying: Paying<L>,
) -> Option<bool> {
    let board = collect_permanents(before, t, player, paying)?;
    let pool = pool_units_for_outcome(before, after, t, player)?;
    let spare = spare_units(before, t, player, paying)?;
    let status: Vec<u8> = (board.permanents.iter())
        .map(|p| u8::from(before.object(p.slot).is_tapped()))
        .collect();
    let target = match target_outcome(after, t, player, paying, &board) {
        TargetOutcome::Match(outcome) => outcome,
        TargetOutcome::Impossible => return Some(false),
        TargetOutcome::OutOfBounds => return None,
    };
    let mut search = Brute {
        s: before,
        t,
        player,
        cost,
        permanents: &board.permanents,
        counter_owners: &board.counter_owners,
        strict_untap: false,
        target: Some(&target),
        seen: BTreeSet::new(),
    };
    search.search(&status, &board.counters, pool, spare)
}

/// The target permanent states, counter counts, and remaining mana pool read from `after`.
struct Outcome {
    status: Vec<u8>,
    counters: Vec<u8>,
    pool: [u8; 6],
    pool_total: usize,
    spare: [u8; 6],
    spare_total: usize,
}

enum TargetOutcome {
    Match(Outcome),
    Impossible,
    OutOfBounds,
}

/// Reads the target outcome from `after`.
fn target_outcome<L: Layout>(
    after: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: Paying<L>,
    board: &Board<L>,
) -> TargetOutcome {
    let target_status: Vec<u8> = board
        .permanents
        .iter()
        .map(|p| {
            if after.object(p.slot).zone() != Zone::Battlefield {
                GONE
            } else if after.object(p.slot).is_tapped() {
                TAPPED
            } else {
                UNTAPPED
            }
        })
        .collect();
    let mut target_counters = Vec::with_capacity(board.counter_owners.len());
    for (cix, &(owner, kind)) in board.counter_owners.iter().enumerate() {
        if target_status[owner] == GONE {
            target_counters.push(0);
            continue;
        }
        let n = kind.left(after, board.permanents[owner].slot);
        if n > u64::from(board.counters[cix]) {
            return TargetOutcome::Impossible;
        }
        target_counters.push(u8::try_from(n).expect("bounded by board.counters"));
    }
    let mut target_pool = [0u8; 6];
    let mut pool_total = 0usize;
    for (dst, n) in target_pool
        .iter_mut()
        .zip(after.player(player).mana().amounts())
    {
        let n = vellum_kernel::UnsignedNumber::to_usize(n);
        if n > UNITS - pool_total {
            return TargetOutcome::OutOfBounds;
        }
        pool_total += n;
        *dst = u8::try_from(n).expect("bounded by UNITS");
    }
    let mut target_spare = [0u8; 6];
    let mut spare_total = 0usize;
    if paying.reads_restrictions(t) {
        for mana in after.player(player).remembered_mana() {
            if paying.accepts(t, mana.restriction, mana.chosen_type) {
                if spare_total >= UNITS - pool_total {
                    return TargetOutcome::OutOfBounds;
                }
                spare_total += 1;
                target_spare[mana.color.index()] += 1;
            }
        }
    }
    TargetOutcome::Match(Outcome {
        status: target_status,
        counters: target_counters,
        pool: target_pool,
        pool_total,
        spare: target_spare,
        spare_total,
    })
}

/// Initial pool units for [`reference_outlet_outcome`]: `before`'s mana pool plus only those
/// hand-mana cards that left `player`'s hand by `after`.
fn pool_units_for_outcome<L: Layout>(
    before: &State<L>,
    after: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Option<Vec<u8>> {
    let mut pool = Vec::new();
    for (k, &n) in before.player(player).mana().amounts().iter().enumerate() {
        let n = vellum_kernel::UnsignedNumber::to_usize(n);
        if n > UNITS - pool.len() {
            return None;
        }
        pool.extend(std::iter::repeat_n(1u8 << k, n));
    }
    if t.can(Capability::HandMana) {
        for &slot in before.hand_by_definition(player).as_slice() {
            if after.object(slot).zone() == Zone::Hand {
                continue;
            }
            if let Some((_, ability)) = before.abilities(t, slot).find(|&(_, a)| is_hand_mana(a)) {
                let mana = ability.produces();
                let n = usize::from(mana.amount);
                if n > UNITS - pool.len() {
                    return None;
                }
                pool.extend(std::iter::repeat_n(mana.colors, n));
            }
        }
    }
    Some(pool)
}

/// Spendable restricted mana already in `player`'s pool at `s`.
fn spare_units<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: Paying<L>,
) -> Option<Vec<u8>> {
    let mut spare = Vec::new();
    if paying.reads_restrictions(t) {
        for mana in s.player(player).remembered_mana() {
            if paying.accepts(t, mana.restriction, mana.chosen_type) {
                if spare.len() >= UNITS {
                    return None;
                }
                spare.push(crate::card::ManaSet::one(mana.color).colors);
            }
        }
    }
    Some(spare)
}

/// The unrestricted mana both searches can start with. Each eligible card in hand
/// exiles only itself, so activating it first leaves every permanent available and
/// lets its mana pay another ability's price (see [CR 605.3a]): "A player may activate
/// an activated mana ability ... whenever they are casting a spell or activating an
/// ability that requires a mana payment".
///
/// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
pub(super) fn pool_units<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    exclude: Bitboard<L::Slot>,
) -> Option<Vec<u8>> {
    let mut pool = Vec::new();
    for (k, &n) in s.player(player).mana().amounts().iter().enumerate() {
        let n = vellum_kernel::UnsignedNumber::to_usize(n);
        if n > UNITS - pool.len() {
            return None;
        }
        pool.extend(std::iter::repeat_n(1u8 << k, n));
    }
    if t.can(Capability::HandMana) {
        for &slot in s.hand_by_definition(player).as_slice() {
            if exclude.contains(slot) {
                continue;
            }
            if let Some((_, ability)) = s.abilities(t, slot).find(|&(_, a)| is_hand_mana(a)) {
                let mana = ability.produces();
                let n = usize::from(mana.amount);
                if n > UNITS - pool.len() {
                    return None;
                }
                pool.extend(std::iter::repeat_n(mana.colors, n));
            }
        }
    }
    Some(pool)
}

/// The permanent in `slot` as the brute force reads it: `None` for a mana ability it does not
/// read.
#[allow(clippy::too_many_arguments)]
fn permanent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: Paying<L>,
    slot: L::Slot,
    owner: usize,
    counters: &mut Vec<u8>,
    counter_owners: &mut Vec<(usize, Uses)>,
) -> Option<Permanent<L>> {
    let (d, o) = (s.derived(slot), s.object(slot));
    let can_tap = !(d.types.intersects(Types::CREATURE)
        && o.is_summoning_sick()
        && !d.keywords.contains(Keywords::HASTE));
    let changes = live_mana_changes(s, t, slot)?;
    let intrinsic = s.intrinsic_mana(t, slot);
    let mut own_mana: Vec<_> = intrinsic_activations(intrinsic, &changes)?
        .into_iter()
        .map(|activation| OwnAbility {
            activation,
            taps: true,
            untaps: false,
            sacrifices: false,
            removes: None,
        })
        .collect();
    let mut outlets = Vec::new();
    let mut slot_counters: Vec<(CounterKind, usize)> = Vec::new();
    for (ability, a) in s.abilities(t, slot) {
        let words = s.ability_words(slot, ability);
        if a.kind() != AbilityKind::Mana
            || a.timing() == Timing::AsInstant
            || super::sequences::used_up(s, slot, ability, a)
            || !spendable(s, t, paying, slot, a)
            || !controls(s, t, player, slot, a, &words)
        {
            continue;
        }
        if is_outlet(a) {
            outlets.push(outlet_cost(a, words, &changes)?);
            continue;
        }
        let removes = if let Some(kind) = removed_counter(a) {
            let n = vellum_kernel::UnsignedNumber::to_u64(s.counters_of(slot, kind));
            if n == 0 {
                continue;
            }
            if n > UNITS as u64 {
                return None;
            }
            let ix = if let Some(&(_, ix)) = slot_counters.iter().find(|&&(k, _)| k == kind) {
                ix
            } else {
                let ix = counters.len();
                counters.push(u8::try_from(n).expect("bounded by UNITS"));
                counter_owners.push((owner, Uses::Counters(kind)));
                slot_counters.push((kind, ix));
                ix
            };
            Some(ix)
        } else if a.limit() != crate::card::Limit::None {
            counters.push(1);
            counter_owners.push((owner, Uses::Limit(ability, a)));
            Some(counters.len() - 1)
        } else {
            None
        };
        let sacrifices = (a.cost().parts().iter())
            .any(|part| matches!(part, CostPart::This(CostAction::Sacrifice)));
        let activation = activation_on(s, t, slot, a, &changes, words)?;
        own_mana.push(OwnAbility {
            activation,
            taps: a.cost().does(CostAction::Tap),
            untaps: a.cost().untaps(),
            sacrifices,
            removes,
        });
    }
    Some(Permanent {
        slot,
        can_tap,
        own_mana,
        outlets,
    })
}

/// An outlet's cost: `None` for one with mana in its cost, a part besides {T} and one
/// permanent chosen on the battlefield, or mana of several kinds at once.
fn outlet_cost(
    a: &Ability,
    words: crate::card::Words,
    changes: &ReferenceChanges,
) -> Option<OutletCost> {
    if !a.cost().mana.is_zero() {
        return None;
    }
    let mut taps_itself = false;
    let mut chosen = None;
    for part in a.cost().parts() {
        if *part == CostPart::This(CostAction::Tap) {
            taps_itself = true;
        } else if let CostPart::Chosen(action @ (CostAction::Sacrifice | CostAction::Tap), c) =
            *part
            && c.zone == Zone::Battlefield
            && c.measure == crate::card::Measure::Count(1)
            && chosen.is_none()
        {
            chosen = Some((action, c));
        } else {
            return None;
        }
    }
    let (action, chosen) = chosen?;
    let product = a.produces();
    let unchanged = ReferenceChanges::default();
    let makes = changed_activation(
        ManaCost::NONE,
        &[(product.colors, product.amount, false)],
        false,
        if taps_itself { changes } else { &unchanged },
    )?
    .makes
    .into_iter()
    .map(|(unrestricted, _)| unrestricted)
    .collect();
    Some(OutletCost {
        taps_itself,
        action,
        chosen,
        words,
        makes,
    })
}

/// The fixed inputs of one [`reference_outlets`] and the positions it has seen.
/// A visited search state: permanent statuses, counter counts, pool units, and spare units.
type BruteState = (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>);

struct Brute<'a, L: Layout> {
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
    cost: ManaCost,
    permanents: &'a [Permanent<L>],
    counter_owners: &'a [(usize, Uses)],
    strict_untap: bool,
    target: Option<&'a Outcome>,
    seen: BTreeSet<BruteState>,
}

/// A permanent's state on the simulated board.
const UNTAPPED: u8 = 0;
const TAPPED: u8 = 1;
const GONE: u8 = 2;
/// Tapped by this payment for its own mana or by an outlet's own {T}. The engine's payability
/// check never untaps such a permanent with {Q} in the same payment (see
/// `crate::mana::sources::can_untap`), so the reference does not either.
const TAPPED_NOW: u8 = 3;
/// Untapped by this payment's {Q}. The payability check reads each permanent once, as it stood
/// when the payment began, so it does not tap one it has untapped (for its {T} or as an
/// outlet's cost) and the reference does not either.
const UNTAPPED_NOW: u8 = 4;
/// Tapped by this payment as an outlet's cost, as Springleaf Drum's "Tap an untapped creature
/// you control" taps Pili-Pala. The payability check may untap it with {Q} after
/// (`crate::mana::rich::outlets`), as the payment's plans do. It then uses it no further, since
/// the plans activate {Q} last, so the reference makes it gone.
const TAPPED_BY_OUTLET: u8 = 5;

/// A tapped permanent's status once it untaps with {Q}.
fn untapped(status: u8) -> u8 {
    if status == TAPPED_BY_OUTLET {
        GONE
    } else {
        UNTAPPED_NOW
    }
}

/// Whether `pool` (unrestricted) and `spare` (spendable restricted) can pay `cost` and leave
/// exactly `target.pool` and `target.spare`.
fn outcome_matches(pool: &[u8], spare: &[u8], cost: ManaCost, target: &Outcome) -> bool {
    let cost_total = usize::try_from(cost.total(0)).expect("a cost fits a usize");
    if pool.len() < target.pool_total
        || spare.len() < target.spare_total
        || pool.len() + spare.len() != cost_total + target.pool_total + target.spare_total
    {
        return false;
    }
    if spare.is_empty() && target.spare_total == 0 {
        let mut symbols = cost.symbols;
        for (dst, &n) in symbols.iter_mut().zip(&target.pool) {
            let Some(sum) = dst.checked_add(n) else {
                return false;
            };
            *dst = sum;
        }
        let combined = ManaCost {
            generic: cost.generic,
            symbols,
            hybrid: cost.hybrid,
            ..cost
        };
        return reference_pays(pool, combined);
    }
    let mut sorted_pool = pool.to_vec();
    sorted_pool.sort_unstable();
    let mut sorted_spare = spare.to_vec();
    sorted_spare.sort_unstable();
    let pool_left_cost = ManaCost::new(0, target.pool);
    let spare_left_cost = ManaCost::new(0, target.spare);
    for left_pool in payments(&sorted_pool, pool_left_cost) {
        for left_spare in payments(&sorted_spare, spare_left_cost) {
            if reference_pays(&[left_pool.as_slice(), &left_spare].concat(), cost) {
                return true;
            }
        }
    }
    false
}

impl<L: Layout> Brute<'_, L> {
    /// Zeroes counter counts owned by permanent `gone` when it leaves the battlefield.
    fn clear_counters_of(&self, counters: &mut [u8], gone: usize) {
        for (cix, &(owner, _)) in self.counter_owners.iter().enumerate() {
            if owner == gone {
                counters[cix] = 0;
            }
        }
    }

    /// Whether the cost is paid from `pool` and `spare`, which pays only the cost, or after one
    /// more mana ability, with the permanents as `status` and `counters` say.
    #[allow(clippy::too_many_lines)]
    fn search(
        &mut self,
        status: &[u8],
        counters: &[u8],
        mut pool: Vec<u8>,
        mut spare: Vec<u8>,
    ) -> Option<bool> {
        if pool.len() + spare.len() > UNITS || self.seen.len() > MOST_POSITIONS {
            return None;
        }
        if let Some(target) = self.target {
            if status == target.status.as_slice()
                && counters == target.counters.as_slice()
                && outcome_matches(&pool, &spare, self.cost, target)
            {
                return Some(true);
            }
        } else if reference_pays(&[pool.as_slice(), &spare].concat(), self.cost) {
            return Some(true);
        }
        pool.sort_unstable();
        spare.sort_unstable();
        if !self.seen.insert((
            status.to_vec(),
            counters.to_vec(),
            pool.clone(),
            spare.clone(),
        )) {
            return Some(false);
        }
        let mut unknown = false;
        let mut try_next =
            |this: &mut Self, status: Vec<u8>, counters: Vec<u8>, pool: Vec<u8>, spare: Vec<u8>| {
                match this.search(&status, &counters, pool, spare) {
                    Some(true) => true,
                    Some(false) => false,
                    None => {
                        unknown = true;
                        false
                    }
                }
            };
        let permanents = self.permanents;
        for (i, p) in permanents.iter().enumerate() {
            if status[i] != GONE {
                for own in &p.own_mana {
                    if own.sacrifices && self.target.is_some_and(|t| t.status[i] != GONE) {
                        continue;
                    }
                    if own.taps && (status[i] != UNTAPPED || !p.can_tap) {
                        continue;
                    }
                    // A {Q} is paid only by a tapped permanent that is not summoning sick.
                    let can_q = if self.strict_untap {
                        matches!(status[i], TAPPED | TAPPED_BY_OUTLET)
                    } else {
                        status[i] == TAPPED
                    };
                    if own.untaps && (!can_q || !p.can_tap) {
                        continue;
                    }
                    if let Some(cix) = own.removes {
                        let min_left = self.target.map_or(0, |t| {
                            if t.status[i] == GONE {
                                0
                            } else {
                                t.counters[cix]
                            }
                        });
                        if counters[cix] <= min_left {
                            continue;
                        }
                    }
                    for left in payments(&pool, own.activation.price) {
                        for (made, only_cost) in &own.activation.makes {
                            let mut next = status.to_vec();
                            let mut next_counters = counters.to_vec();
                            if own.sacrifices {
                                next[i] = GONE;
                                self.clear_counters_of(&mut next_counters, i);
                            } else if own.taps {
                                next[i] = if self.strict_untap {
                                    TAPPED_NOW
                                } else {
                                    TAPPED
                                };
                            } else if own.untaps {
                                next[i] = if self.strict_untap {
                                    untapped(status[i])
                                } else {
                                    UNTAPPED
                                };
                            }
                            if let Some(cix) = own.removes
                                && next[i] != GONE
                            {
                                next_counters[cix] -= 1;
                            }
                            let mut p2 = left.clone();
                            p2.extend(made);
                            let mut s2 = spare.clone();
                            s2.extend(only_cost);
                            if try_next(self, next, next_counters, p2, s2) {
                                return Some(true);
                            }
                        }
                    }
                }
            }
            // Its outlets, each taking any permanent its cost accepts.
            if status[i] == GONE {
                continue;
            }
            for outlet in &p.outlets {
                if outlet.taps_itself && (status[i] != UNTAPPED || !p.can_tap) {
                    continue;
                }
                for j in 0..permanents.len() {
                    if !self.accepts(outlet, i, j, status) {
                        continue;
                    }
                    if outlet.action == CostAction::Sacrifice
                        && self.target.is_some_and(|t| t.status[j] != GONE)
                    {
                        continue;
                    }
                    let mut next = status.to_vec();
                    let mut next_counters = counters.to_vec();
                    if outlet.taps_itself {
                        next[i] = if self.strict_untap {
                            TAPPED_NOW
                        } else {
                            TAPPED
                        };
                    }
                    next[j] = if outlet.action == CostAction::Sacrifice {
                        self.clear_counters_of(&mut next_counters, j);
                        GONE
                    } else if self.strict_untap {
                        TAPPED_BY_OUTLET
                    } else {
                        TAPPED
                    };
                    for made in &outlet.makes {
                        let mut p2 = pool.clone();
                        p2.extend(made);
                        if try_next(self, next.clone(), next_counters.clone(), p2, spare.clone()) {
                            return Some(true);
                        }
                    }
                }
            }
        }
        (!unknown).then_some(false)
    }

    /// Whether `outlet`, of the permanent at place `i`, may take the permanent at place `j`.
    fn accepts(&self, outlet: &OutletCost, i: usize, j: usize, status: &[u8]) -> bool {
        let slot = self.permanents[j].slot;
        status[j] != GONE
            && !(outlet.chosen.other && i == j)
            && !(outlet.action == CostAction::Tap
                && (status[j] != UNTAPPED || (outlet.taps_itself && i == j)))
            && outlet
                .chosen
                .filter
                .matches(self.s, self.t, slot, self.player, &outlet.words)
    }
}
