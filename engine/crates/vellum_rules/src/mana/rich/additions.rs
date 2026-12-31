//! The mana that triggered mana abilities add to one activation of a rich source, and the sets of
//! different colors that one can make.
//!
//! Implements: none. `mana::changes` declares the rules of CR 106.12 and CR 605.

use vellum_kernel::UnsignedNumber;

use super::super::KINDS;
use super::super::changes::{self, MatchingChanges};
use super::RichActivation;
use super::terms::EvaluatedTerm;
use crate::fixed::Full;

/// Records `act`, whose own terms are settled, with the mana that triggered mana abilities add:
/// `fixed`, and from kind `from` on what is added once if the tap makes some of a kind
/// ([`MatchingChanges::if_produced`]). Where the player's choice of kinds decides whether it
/// does, as a land that taps for one mana of any type leaves open, each way to make some and the
/// way to make none is an activation of its own, so that each says exactly what it makes.
pub(super) fn record_additions<M: UnsignedNumber, S>(
    act: RichActivation<M>,
    changes: &MatchingChanges<S>,
    from: usize,
    fixed: [u64; KINDS],
    activations: &mut Vec<RichActivation<M>>,
) -> Result<(), Full> {
    let own = usize::from(act.own_term_count);
    let asked = (from..KINDS).find(|&k| {
        (changes.if_produced[k] > 0 || changes.added_as.if_produced[k] > 0)
            && act.own_terms().iter().any(|t| t.kinds & (1 << k) != 0)
    });
    let Some(k) = asked else {
        return record(act, changes, fixed, activations);
    };
    let bit = 1u8 << k;
    let mut more = fixed;
    more[k] = more[k]
        .checked_add(changes.if_produced[k])
        .ok_or(Full::here())?;
    if let Some(to) = changes.added_as.color {
        let as_color = &mut more[to.index()];
        *as_color = (as_color.checked_add(changes.added_as.if_produced[k])).ok_or(Full::here())?;
    }
    if act.own_terms().iter().any(|t| t.kinds == bit) {
        return record_additions(act, changes, k + 1, more, activations);
    }
    for i in 0..own {
        let term = act.terms[i];
        if term.kinds & bit == 0 || act.terms[..i].contains(&term) {
            continue;
        }
        let mut making = act;
        if term.uniform || term.amount == M::ONE {
            making.terms[i].kinds = bit;
        } else {
            // One of the term's mana is of the kind, and the rest is still the player's choice.
            making.terms[i].amount = term.amount - M::ONE;
            *making.terms.get_mut(own).ok_or(Full::here())? = EvaluatedTerm {
                kinds: bit,
                amount: M::ONE,
                uniform: false,
            };
            making.own_term_count += 1;
        }
        record_additions(making, changes, k + 1, more, activations)?;
    }
    let mut without = act;
    for term in &mut without.terms[..own] {
        term.kinds &= !bit;
    }
    record_additions(without, changes, k + 1, fixed, activations)
}

/// The terms of each set of `n` different colors: one mana of each.
pub(super) fn sets_of_colors(n: u64) -> Vec<Vec<(u8, u64, bool)>> {
    (1..=vellum_card::Colors::ALL.0)
        .filter(|set| u64::from(set.count_ones()) == n)
        .map(|set| {
            (0..KINDS)
                .filter(|k| set & (1 << k) != 0)
                .map(|k| (1 << k, 1, false))
                .collect()
        })
        .collect()
}

/// Records `act` with `fixed`, the mana of any color, and what is added of a type made as another
/// color, which follows the types its own terms may make.
pub(super) fn record<M: UnsignedNumber, S>(
    mut act: RichActivation<M>,
    changes: &MatchingChanges<S>,
    fixed: [u64; KINDS],
    activations: &mut Vec<RichActivation<M>>,
) -> Result<(), Full> {
    let own = usize::from(act.own_term_count);
    let mut count = own;
    changes::append_extra_mana(&mut act.terms, own, &mut count, fixed, changes.any_color)?;
    let made = act.own_terms().iter().fold(0, |all, term| all | term.kinds);
    let kinds = changes::kinds_as(changes.added_as.color, made);
    if changes.added_as.type_produced > 0 && kinds != 0 {
        *act.terms.get_mut(count).ok_or(Full::here())? = EvaluatedTerm {
            kinds,
            amount: M::try_from_u64(changes.added_as.type_produced).ok_or(Full::here())?,
            uniform: false,
        };
        count += 1;
    }
    act.term_count = u8::try_from(count).expect("fits u8");
    activations.push(act);
    Ok(())
}
