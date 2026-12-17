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
    /// Index into the search's counter counts when the cost removes a counter from this permanent.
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
    let mut permanents: Vec<Permanent<L>> = Vec::new();
    let mut counters: Vec<u8> = Vec::new();
    for &slot in s.battlefield() {
        if s.controller(slot) != player || super::payment::mana_locked(s, t, player, slot) {
            continue;
        }
        // The search taps and sacrifices permanents one slot at a time, so a stack of
        // identical tokens, one slot standing for several permanents, is more than it reads.
        if s.multiplicity(slot) > 1 {
            return None;
        }
        permanents.push(permanent(s, t, player, paying, slot, &mut counters)?);
    }
    if permanents.len() > MOST_PERMANENTS {
        return None;
    }
    let pool = pool_units(s, t, player, Bitboard::EMPTY)?;
    let status: Vec<u8> = (permanents.iter())
        .map(|p| u8::from(s.object(p.slot).is_tapped()))
        .collect();
    let mut search = Brute {
        s,
        t,
        player,
        cost,
        permanents: &permanents,
        seen: BTreeSet::new(),
    };
    search.search(&status, &counters, pool, Vec::new())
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
fn permanent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: Paying<L>,
    slot: L::Slot,
    counters: &mut Vec<u8>,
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
                slot_counters.push((kind, ix));
                ix
            };
            Some(ix)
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

impl<L: Layout> Brute<'_, L> {
    /// Whether the cost is paid from `pool` and `spare`, which pays only the cost, or after one
    /// more mana ability, with the permanents as `status` and `counters` say.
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
        if reference_pays(&[pool.as_slice(), &spare].concat(), self.cost) {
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
                    if own.taps && (status[i] != UNTAPPED || !p.can_tap) {
                        continue;
                    }
                    // A {Q} is paid only by a tapped permanent that is not summoning sick: one
                    // tapped as the payment began, or one an outlet's cost tapped.
                    if own.untaps && (!matches!(status[i], TAPPED | TAPPED_BY_OUTLET) || !p.can_tap)
                    {
                        continue;
                    }
                    if own.removes.is_some_and(|cix| counters[cix] == 0) {
                        continue;
                    }
                    for left in payments(&pool, own.activation.price) {
                        for (made, only_cost) in &own.activation.makes {
                            let mut next = status.to_vec();
                            if own.sacrifices {
                                next[i] = GONE;
                            } else if own.taps {
                                next[i] = TAPPED_NOW;
                            } else if own.untaps {
                                next[i] = untapped(status[i]);
                            }
                            let mut next_counters = counters.to_vec();
                            if let Some(cix) = own.removes {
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
                    let mut next = status.to_vec();
                    if outlet.taps_itself {
                        next[i] = TAPPED_NOW;
                    }
                    next[j] = if outlet.action == CostAction::Sacrifice {
                        GONE
                    } else {
                        TAPPED_BY_OUTLET
                    };
                    for made in &outlet.makes {
                        let mut p2 = pool.clone();
                        p2.extend(made);
                        if try_next(self, next.clone(), counters.to_vec(), p2, spare.clone()) {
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
