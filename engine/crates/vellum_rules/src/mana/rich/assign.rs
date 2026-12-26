//! The ways to choose the kinds of the mana that one activation makes.
//!
//! Implements: none. Enumerates mana assignments for `mana::rich`.

use vellum_kernel::UnsignedNumber;

use crate::fixed::Full;

use super::super::KINDS;
use super::RichSupply;
use super::terms::EvaluatedTerm;

/// Calls `f` with `made` and each way to choose the kinds of `terms` from `ix` on.
pub(super) fn assign_terms<M: UnsignedNumber>(
    terms: &[EvaluatedTerm<M>],
    ix: usize,
    made: &mut [M; KINDS],
    f: &mut dyn FnMut([M; KINDS]) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let Some(&term) = terms.get(ix) else {
        return f(*made);
    };
    if term.kinds.is_power_of_two() {
        let k = term.kinds.trailing_zeros() as usize;
        made[k] = made[k].checked_add(term.amount).ok_or(Full::here())?;
        let cont = assign_terms(terms, ix + 1, made, f);
        made[k] -= term.amount;
        return cont;
    }
    if term.uniform {
        for k in 0..KINDS {
            if term.kinds & (1 << k) != 0 {
                made[k] = made[k].checked_add(term.amount).ok_or(Full::here())?;
                let cont = assign_terms(terms, ix + 1, made, f);
                made[k] -= term.amount;
                if !cont? {
                    return Ok(false);
                }
            }
        }
        return Ok(true);
    }
    assign_each_of(term.kinds, 0, term.amount, made, &mut |m| {
        assign_terms(terms, ix + 1, m, f)
    })
}

/// Calls `f` with `made` and each way to divide `left` mana among `kinds`, from the kind `from` on.
pub(super) fn assign_each_of<M: UnsignedNumber>(
    kinds: u8,
    from: usize,
    left: M,
    made: &mut [M; KINDS],
    f: &mut dyn FnMut(&mut [M; KINDS]) -> Result<bool, Full>,
) -> Result<bool, Full> {
    if left.is_zero() {
        return f(made);
    }
    for k in from..KINDS {
        if kinds & (1 << k) == 0 {
            continue;
        }
        let rest_mask = kinds & !((1u8 << (k + 1)).wrapping_sub(1));
        let min_n = if rest_mask == 0 { left.to_u64() } else { 0 };
        for n in (min_n..=left.to_u64()).rev() {
            let n = M::try_from_u64(n).expect("bounded by the term");
            made[k] = made[k].checked_add(n).ok_or(Full::here())?;
            let cont = assign_each_of(kinds, k + 1, left - n, made, f);
            made[k] -= n;
            if !cont? {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    Ok(true)
}

/// Calls `f` with `units` and those of `terms` from `ix` on.
pub(super) fn assign_term_units<M: UnsignedNumber>(
    terms: &[EvaluatedTerm<M>],
    ix: usize,
    mut units: RichSupply,
    f: &mut dyn FnMut(RichSupply) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let Some(&term) = terms.get(ix) else {
        return f(units);
    };
    // One mana of a kind chosen from several, as Talon Gates of Madara's "Add one mana of any
    // color", is one unit of those kinds: the payability checks that read these units choose
    // its kind when they spend it, as they do for a term whose mana may be of different kinds.
    // Only several mana that must all be one kind are tried a kind at a time.
    if !term.uniform || term.kinds.is_power_of_two() || term.amount <= M::ONE {
        units.add(term.kinds, term.amount.to_i64());
        return assign_term_units(terms, ix + 1, units, f);
    }
    for k in 0..KINDS {
        if term.kinds & (1 << k) != 0 {
            let mut next = units;
            next.add(1 << k, term.amount.to_i64());
            if !assign_term_units(terms, ix + 1, next, f)? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}
