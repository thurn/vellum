//! The types of mana that permanents "could produce" ([`Kinds::CouldProduce`]), with what
//! replacement effects make of their mana.
//!
//! Implements: none. `mana::changes` declares the rules of CR 106.7.

use vellum_card::{Ability, AbilityKind, Amount, CostAction, Filter, Kinds, ObjectAbility, Words};

use super::{MatchingChanges, matching, own_kinds};
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::KINDS;
use crate::state::State;
use crate::table::{GameTable, counted_removal};

/// The colors that permanents matching `filter` could produce, as [`Kinds::ColorsCouldProduce`]
/// reads them: [`could_produce`] without {C}, which is no color (see CR 105.1).
pub(in crate::mana) fn colors_could_produce<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
    filter: &Filter,
    words: &Words,
) -> u8 {
    could_produce(s, t, controller, filter, words) & vellum_card::Colors::ALL.0
}

/// What the replacement effects that apply to a tap of one permanent make of the types of its mana
/// ([CR 106.7]): "The type of mana a permanent could produce at any time includes any type of mana
/// that an ability of that permanent would produce if the ability were to resolve at that time,
/// taking into account any applicable replacement effects in any possible order."
///
/// [CR 106.7]: https://yawgatog.com/resources/magic-rules/#R1067
struct Replaced<S> {
    changes: Option<MatchingChanges<S>>,
}

impl<S: crate::ids::SlotId> Replaced<S> {
    fn of<L: Layout<Slot = S>>(s: &State<L>, t: &GameTable, slot: S) -> Self {
        let changes = (s.has_mana_changes())
            .then(|| matching(s, t, (s.controller(slot), slot)).ok())
            .flatten()
            .filter(MatchingChanges::can_replace);
        Replaced { changes }
    }

    /// The types that an ability making `amount` mana makes through the effects, and whether some
    /// order of them leaves the ability its own types. An ability without {T} is not replaced.
    fn kinds(&self, taps: bool, amount: u64) -> (u8, bool) {
        let Some(changes) = self.changes.as_ref().filter(|_| taps && amount > 0) else {
            return (0, true);
        };
        (changes.products(amount).iter()).fold((0, false), |(kinds, own), product| {
            match product.mana {
                Some(mana) => (kinds | mana.colors, own),
                None => (kinds, true),
            }
        })
    }
}

/// How much mana `amount` of a term of `a` is, 1 where that can't be counted here.
fn amount_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    (ability, a): (ObjectAbility, &Ability),
    amount: Amount,
) -> u64 {
    if let Amount::Fixed(n) = amount {
        n.into()
    } else if counted_removal(a).is_some() {
        // Its cost is ignored (see CR 106.7), so some number is removed.
        1
    } else if amount == Amount::X && crate::table::tap_x_mana(a).is_some() {
        // So is how many permanents its cost taps.
        1
    } else {
        let words = Some(s.ability_words(t, slot, ability));
        crate::interpret::amount_through(s, t, slot, amount, words).map_or(1, u64::from)
    }
}

/// The types of mana that the permanent in `slot` could produce ([`could_produce`]), read as it is
/// now: a tapped land could still produce what it makes for {T} (see CR 106.7).
#[cold]
#[inline(never)]
pub(in crate::mana) fn permanent_could_produce<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> u8 {
    (s.battlefield().iter().zip(each_could_produce(s, t)))
        .find(|&(&other, _)| other == slot)
        .map_or(0, |(_, kinds)| kinds)
}

/// The union of mana types that permanents matching `filter` (evaluated for `controller` with
/// `words`) could produce (see CR 106.7), ignoring costs and tapped state and reading only
/// abilities of the permanents themselves (not `ManaChange::Adds` triggers), through the effects
/// that replace what they make ([`Replaced`]). Abilities whose
/// own product is [`Kinds::CouldProduce`] or [`Kinds::ColorsCouldProduce`] start empty and are iterated to their least fixed
/// point in at most six rounds.
#[cold]
#[inline(never)]
pub(in crate::mana) fn could_produce<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
    filter: &Filter,
    words: &Words,
) -> u8 {
    (s.battlefield().iter().zip(each_could_produce(s, t)))
        .filter(|&(&slot, kinds)| kinds != 0 && filter.matches(s, t, slot, controller, words))
        .fold(0u8, |out, (_, kinds)| out | kinds)
}

/// The types of mana that each permanent could produce, in the order of the battlefield
/// ([`could_produce`]).
fn each_could_produce<L: Layout>(s: &State<L>, t: &GameTable) -> Vec<u8> {
    let battlefield = s.battlefield();
    let mut known = vec![0u8; battlefield.len()];
    // The terms that read what other permanents could produce, of abilities that keep their own
    // types: the permanent's place, what the term reads, the types it keeps and its words.
    let mut dynamic = Vec::new();
    for (i, &slot) in battlefield.iter().enumerate() {
        let replaced = Replaced::of(s, t, slot);
        let intrinsic = s.intrinsic_mana(t, slot);
        if intrinsic != 0 {
            let (made, own) = replaced.kinds(true, 1);
            known[i] |= made | if own { intrinsic } else { 0 };
        }
        for (ability, a) in s.abilities(t, slot) {
            if a.kind() != AbilityKind::Mana {
                continue;
            }
            let amount = |of| amount_of(s, t, slot, (ability, a), of);
            let total = (a.product().iter())
                .fold(0_u64, |all, term| all.saturating_add(amount(term.amount)));
            let (made, own) = replaced.kinds(a.cost().does(CostAction::Tap), total);
            known[i] |= made;
            if !own {
                continue;
            }
            for term in a.product() {
                if amount(term.amount) == 0 {
                    continue;
                }
                let words = || s.ability_words(t, slot, ability);
                if let Kinds::CouldProduce(filter) = term.kinds {
                    dynamic.push((i, filter, u8::MAX, words()));
                } else if let Kinds::ColorsCouldProduce(filter) = term.kinds {
                    dynamic.push((i, filter, vellum_card::Colors::ALL.0, words()));
                } else {
                    known[i] |= own_kinds(s, t, slot, term.kinds, &words);
                }
            }
        }
    }
    for _ in 0..KINDS {
        let mut changed = false;
        for &(i, read, kept, ref words) in &dynamic {
            let reader = s.controller(battlefield[i]);
            let added = (battlefield.iter().zip(&known))
                .filter(|&(&other, &kinds)| kinds != 0 && read.matches(s, t, other, reader, words))
                .fold(0u8, |added, (_, &kinds)| added | (kinds & kept));
            changed |= known[i] | added != known[i];
            known[i] |= added;
        }
        if !changed {
            break;
        }
    }
    known
}
