//! The mana that replacement effects have a tap make in place of its own, and whether the order they
//! apply in changes it.
//!
//! Implements: none. `mana::changes` declares the rules of CR 106.12.

use super::{Product, Replacement};
use crate::mana::KINDS;

/// What a replacement has a tap make in place of its own mana: `amount` mana of one of `colors`.
/// The player who taps the permanent chooses the one among several ([`super::MatchingChanges::choose`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::mana) struct Instead {
    pub(in crate::mana) colors: u8,
    pub(in crate::mana) amount: u64,
}

impl Instead {
    /// It as a term of an activation: its kinds, its amount, and whether that is all of one kind that
    /// is still to be chosen.
    pub(in crate::mana) fn term(self) -> (u8, u64, bool) {
        let chosen = self.amount > 1 && !self.colors.is_power_of_two();
        (self.colors, self.amount, chosen)
    }
}

impl Product {
    /// This product for each kind that its player may choose for it.
    pub(in crate::mana) fn each_kind(self) -> impl Iterator<Item = Product> {
        let kinds = self.mana.map_or(1, |mana| mana.colors);
        (0..KINDS)
            .map(|k| 1u8 << k)
            .filter(move |kind| kinds & kind != 0)
            .map(move |colors| Product {
                mana: self.mana.map(|mana| Instead { colors, ..mana }),
                ..self
            })
    }

    /// The same product written one way, for comparing what orders of replacements make: two
    /// times one {C} is two {C}.
    fn plain(self) -> Product {
        match self.mana {
            Some(mana) => Product {
                mana: Some(Instead {
                    amount: mana.amount.saturating_mul(self.multiplier),
                    ..mana
                }),
                multiplier: 1,
            },
            None => self,
        }
    }
}

impl Product {
    /// Whether `other` is this product with one of the kinds that its player may choose for it.
    pub(in crate::mana) fn covers(self, other: Product) -> bool {
        match (self.plain().mana, other.plain().mana) {
            (Some(all), Some(one)) => all.amount == one.amount && one.colors & !all.colors == 0,
            _ => self == other,
        }
    }
}

/// What the player who taps a permanent chooses among where every effect that applies either
/// changes the type of all the mana ([`super::ManaChange::ReplaceType`]) or multiplies it: as much
/// mana whatever the order, of the type that is applied last (see CR 616.1). So the question is
/// which type, as for a land whose abilities make several, and not which effect applies next. Only
/// the results in `allowed` are offered, unless it is empty. `None` where the orders differ by more, or
/// where there is one type and nothing to choose.
pub(super) fn one_of_types<S>(
    amount: u64,
    initial: Product,
    replacements: &[(Option<S>, Replacement)],
    allowed: &[Product],
) -> Option<Product> {
    let types_alone = (replacements.iter())
        .all(|(_, effect)| matches!(effect, Replacement::Type(_) | Replacement::Multiply(_)));
    if !types_alone {
        return None;
    }
    let all = outcomes(
        amount,
        initial,
        replacements.iter().map(|&(_, effect)| effect),
    );
    let any_allowed = all.iter().any(|product| allowed.contains(product));
    let mut offered = (all.into_iter())
        .filter(|product| !any_allowed || allowed.contains(product))
        .map(Product::plain);
    let first = offered.next()?;
    let mut made = first.mana?;
    for product in offered {
        made.colors |= product.mana?.colors;
    }
    (made.colors != first.mana?.colors).then_some(Product {
        mana: Some(made),
        ..first
    })
}

/// Whether each order of applying `unused` makes the same mana, of an ability that makes `amount`,
/// where any of `candidates`, each its place in `unused` and the product after it, may be first:
/// then its player has nothing to choose.
pub(super) fn makes_the_same<S>(
    amount: u64,
    candidates: &[(usize, Product)],
    unused: &[(Option<S>, Replacement)],
) -> bool {
    let mut made: Option<Product> = None;
    (candidates.iter()).all(|&(first, product)| {
        let remaining = (unused.iter().enumerate())
            .filter_map(|(i, &(_, effect))| (i != first).then_some(effect));
        (outcomes(amount, product, remaining).into_iter())
            .all(|way| *made.get_or_insert(way.plain()) == way.plain())
    })
}

/// All distinct products of applying `effects` to `initial` in any order.
pub(super) fn outcomes(
    amount: u64,
    initial: Product,
    effects: impl IntoIterator<Item = Replacement>,
) -> Vec<Product> {
    let mut groups: Vec<(Replacement, usize)> = Vec::new();
    for effect in effects {
        if let Some((_, n)) = groups.iter_mut().find(|(existing, _)| *existing == effect) {
            *n += 1;
        } else {
            groups.push((effect, 1));
        }
    }
    // A linear list: there are few effects, and the engine crates may not use hashed sets.
    let mut seen = Vec::new();
    let mut products = Vec::new();
    product_outcomes(amount, initial, &mut groups, &mut seen, &mut products);
    products
}

/// Identical effects are interchangeable, but each instance can still apply once.
fn product_outcomes(
    amount: u64,
    product: Product,
    groups: &mut [(Replacement, usize)],
    seen: &mut Vec<(Product, Vec<usize>)>,
    products: &mut Vec<Product>,
) {
    let state = (product, groups.iter().map(|&(_, n)| n).collect::<Vec<_>>());
    if seen.contains(&state) {
        return;
    }
    seen.push(state);
    let mut applied = false;
    for i in 0..groups.len() {
        let (effect, count) = groups[i];
        if count > 0
            && let Some(next) = effect.apply(amount, product)
        {
            applied = true;
            groups[i].1 -= 1;
            product_outcomes(amount, next, groups, seen, products);
            groups[i].1 += 1;
        }
    }
    if !applied && !products.contains(&product) {
        products.push(product);
    }
}
