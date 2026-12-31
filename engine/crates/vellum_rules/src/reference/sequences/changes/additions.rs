//! What triggered mana abilities add to one reference activation.
//!
//! Implements: none. Enumerates the mana outcomes for the independent payment reference.

use crate::card::ManaCost;

use super::{Activation, COLORS, ReferenceChanges, ReferenceReplacement, colored_as};
use super::{NO_COLOR, colors_of};

/// Enumerates the reference products directly by rewriting the list of mana terms.
pub(in crate::reference) fn changed_activation(
    price: ManaCost,
    terms: &[(u8, u8, bool)],
    restricted: bool,
    changes: &ReferenceChanges,
) -> Option<Activation> {
    if terms.is_empty() {
        return Some(Activation::of(price, &[]));
    }
    let mut result = Activation::of(price, &[]);
    result.makes.clear();
    let mut frontier = vec![(terms.to_vec(), changes.replacements.clone())];
    let mut seen = Vec::new();
    while let Some((terms, unused)) = frontier.pop() {
        let total: usize = terms
            .iter()
            .map(|&(_, amount, _)| usize::from(amount))
            .sum();
        let mut next_found = false;
        for (i, &effect) in unused.iter().enumerate() {
            if unused[..i].contains(&effect) || total == 0 {
                continue;
            }
            let next = match effect {
                ReferenceReplacement::Replace(min, mana) if total >= usize::from(min) => {
                    vec![(mana.colors, mana.amount, false)]
                }
                ReferenceReplacement::Replace(..) => continue,
                ReferenceReplacement::Type(kinds) => {
                    vec![(kinds, u8::try_from(total).ok()?, true)]
                }
                ReferenceReplacement::Fade(faded)
                    if terms.iter().all(|&(kinds, ..)| kinds & faded == 0) =>
                {
                    continue;
                }
                ReferenceReplacement::Fade(faded) => (terms.iter())
                    .map(|&(kinds, amount, uniform)| {
                        let kinds = if kinds & faded == 0 {
                            kinds
                        } else {
                            kinds & !faded | NO_COLOR
                        };
                        (kinds, amount, uniform)
                    })
                    .collect(),
                // It applies to no mana that is all colorless.
                ReferenceReplacement::Color(_)
                    if terms.iter().all(|&(kinds, ..)| colors_of(kinds) == 0) =>
                {
                    continue;
                }
                ReferenceReplacement::Color(color) => terms
                    .iter()
                    .map(|&(kinds, amount, uniform)| (colored_as(color, kinds), amount, uniform))
                    .collect(),
                ReferenceReplacement::Multiply(by) => {
                    let mut next = Vec::new();
                    for &(kinds, amount, uniform) in &terms {
                        if kinds.is_power_of_two() || uniform {
                            next.push((kinds, amount.checked_mul(by)?, uniform));
                        } else {
                            next.extend(std::iter::repeat_n(
                                (kinds, by, true),
                                usize::from(amount),
                            ));
                        }
                    }
                    next
                }
            };
            next_found = true;
            let mut left = unused.clone();
            left.remove(i);
            let state = (next, left);
            if !seen.contains(&state) {
                if seen.len() >= 512 {
                    return None;
                }
                seen.push(state.clone());
                frontier.push(state);
            }
        }
        if !next_found {
            let activation = with_additions(price, &terms, restricted, changes);
            for made in activation.makes {
                if !result.makes.contains(&made) {
                    result.makes.push(made);
                }
            }
        }
    }
    Some(result)
}

fn with_additions(
    price: ManaCost,
    own_terms: &[(u8, u8, bool)],
    restricted: bool,
    changes: &ReferenceChanges,
) -> Activation {
    let extra_terms = changes.terms.as_slice();
    let type_produced = changes.type_produced;
    if type_produced == 0
        && changes.if_produced == [0; 6]
        && changes.as_color == 0
        && changes.reserved.is_empty()
    {
        return Activation::of_split(price, own_terms, extra_terms, restricted);
    }
    // Expand the product to concrete colors before adding triggered mana.
    let mut makes: Vec<Vec<u8>> = vec![Vec::new()];
    for &(kinds, amount, uniform) in own_terms {
        let single_kinds: Vec<u8> = (0..6)
            .map(|k| 1u8 << k)
            .filter(|k| kinds & k != 0)
            .collect();
        if uniform || amount == 1 || single_kinds.len() == 1 {
            makes = makes
                .iter()
                .flat_map(|made| {
                    single_kinds.iter().map(move |&kind| {
                        let mut more = made.clone();
                        more.extend(std::iter::repeat_n(kind, usize::from(amount)));
                        more
                    })
                })
                .collect();
        } else {
            for _ in 0..amount {
                makes = makes
                    .iter()
                    .flat_map(|made| {
                        single_kinds.iter().map(move |&kind| {
                            let mut more = made.clone();
                            more.push(kind);
                            more
                        })
                    })
                    .collect();
            }
        }
    }
    let mut result_makes = Vec::with_capacity(makes.len());
    for made in makes {
        let produced_mask = made.iter().copied().fold(0u8, |acc, k| acc | k);
        let (mut unres, mut res) = if restricted {
            (Vec::new(), made)
        } else {
            (made, Vec::new())
        };
        for &(kinds, amount, _) in extra_terms {
            unres.extend(std::iter::repeat_n(kinds, usize::from(amount)));
        }
        unres.extend(std::iter::repeat_n(
            produced_mask,
            usize::from(type_produced),
        ));
        for (k, &n) in changes.if_produced.iter().enumerate() {
            if produced_mask & (1 << k) != 0 {
                unres.extend(std::iter::repeat_n(1u8 << k, usize::from(n)));
            }
        }
        for (k, &n) in changes.if_produced_as.iter().enumerate() {
            if produced_mask & (1 << k) != 0 {
                unres.extend(std::iter::repeat_n(changes.as_color, usize::from(n)));
            }
        }
        // A colored type made is added as the color, and colorless stays.
        let colorless = produced_mask & !COLORS;
        let colored = if produced_mask & COLORS == 0 {
            0
        } else {
            changes.as_color
        };
        unres.extend(std::iter::repeat_n(
            colorless | colored,
            usize::from(changes.type_produced_as),
        ));
        res.extend(&changes.reserved);
        let pair = (unres, res);
        if !result_makes.contains(&pair) {
            result_makes.push(pair);
        }
    }
    Activation {
        makes: result_makes,
        ..Activation::of(price, &[])
    }
}
