//! The mana that replacement effects have a tap make in place of its own, and whether the order they
//! apply in changes it.
//!
//! Implements: none. `mana::changes` declares the rules of CR 106.12.

use vellum_card::ManaColor;

use super::{Product, Replacement};
use crate::mana::KINDS;

const COLORLESS: u8 = 1 << ManaColor::Colorless.index();

/// The bits of [`Product::recolored`] for the colors whose mana becomes colorless. The three bits
/// above them hold the color that all other colored mana becomes, by its index and one, or 0 for none.
const FADED: u8 = 0b1_1111;
const BECOMES: u32 = 5;

/// The kinds that `kinds`, a choice of an ability's own mana, are once effects have changed its colors
/// as `recolored` says ([`Product::recolored`]). Colorless mana stays.
pub(in crate::mana) const fn recolor_kinds(recolored: u8, kinds: u8) -> u8 {
    let faded = kinds & recolored & FADED;
    let colored = kinds & FADED & !recolored;
    let becomes = recolored >> BECOMES;
    let mut out = kinds & COLORLESS;
    if faded != 0 {
        out |= COLORLESS;
    }
    if colored != 0 {
        out |= if becomes == 0 {
            colored
        } else {
            1 << (becomes - 1)
        };
    }
    out
}

/// The kinds that mana of a type made, one of `kinds`, may be where colored mana becomes `color`.
pub(in crate::mana) fn kinds_as(color: Option<ManaColor>, kinds: u8) -> u8 {
    color.map_or(kinds, |color| {
        recolor_kinds(recoloring(1 << color.index()), kinds)
    })
}

/// What [`Product::recolored`] is where all colored mana becomes `color`, one bit.
pub(in crate::mana) fn recoloring(color: u8) -> u8 {
    let place = u8::try_from(color.trailing_zeros()).expect("a color's bit fits in u8");
    (place + 1) << BECOMES
}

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
    /// This product once all its colored mana becomes `color`, one bit. `None` where it is known to
    /// make colorless mana alone, which the change does not apply to.
    pub(super) fn recolor(self, color: u8, original_kinds: u8) -> Option<Product> {
        let Some(mana) = self.mana else {
            let own = self.own_kinds(original_kinds);
            return (original_kinds == 0 || own != COLORLESS).then(|| Product {
                recolored: self.recolored & FADED | recoloring(color),
                ..self
            });
        };
        (mana.colors & !COLORLESS != 0).then(|| Product {
            mana: Some(Instead {
                colors: recolor_kinds(recoloring(color), mana.colors),
                ..mana
            }),
            ..self
        })
    }

    /// This product once its mana of `color`, one bit, becomes colorless
    /// ([`super::ManaChange::ColorlessOf`]). `None` where it is known to make none of that color.
    pub(super) fn fade(self, color: u8, original_kinds: u8) -> Option<Product> {
        let Some(mana) = self.mana else {
            let known = original_kinds != 0;
            if known && self.own_kinds(original_kinds) & color == 0 {
                return None;
            }
            let recolored = if self.recolored & !FADED == 0 {
                self.recolored | color
            } else if self.recolored & !FADED == recoloring(color) {
                // Every color had become this one.
                FADED
            } else {
                self.recolored
            };
            return Some(Product { recolored, ..self });
        };
        (mana.colors & color != 0).then(|| Product {
            mana: Some(Instead {
                colors: recolor_kinds(color, mana.colors),
                ..mana
            }),
            ..self
        })
    }

    /// The kinds that `kinds`, of the ability's own mana, are in this product.
    pub(in crate::mana) const fn own_kinds(self, kinds: u8) -> u8 {
        recolor_kinds(self.recolored, kinds)
    }

    /// The kind that the ability's own mana of `color` is in this product.
    pub(in crate::mana) fn own_color(self, color: ManaColor) -> ManaColor {
        let own = recolor_kinds(self.recolored, 1 << color.index());
        ManaColor::ALL[own.trailing_zeros() as usize]
    }

    /// Has each of `units`, a color of the ability's own mana and how much of it, be as this product
    /// makes it.
    pub(in crate::mana) fn recolor_units<N>(self, units: &mut [(ManaColor, N)]) {
        for (color, _) in units {
            *color = self.own_color(*color);
        }
    }

    /// This product for an activation that names `color` of an ability making `amount` mana of one
    /// kind: where an effect says the color, even the one named, it is mana made in place of the
    /// ability's own, so that the ability's instructions choose no other color for it.
    pub(in crate::mana) fn replacing(self, color: ManaColor, amount: u64) -> Product {
        if self.mana.is_some() || self.recolored == 0 || color == ManaColor::Colorless {
            return self;
        }
        let own = self.own_color(color);
        if own == color && self.recolored & !FADED == 0 {
            // No effect says anything of this color.
            return self;
        }
        Product {
            mana: Some(Instead {
                colors: 1 << own.index(),
                amount,
            }),
            recolored: 0,
            ..self
        }
    }

    /// Whether this product makes mana other than the kinds the ability names, so that which of
    /// two basic land types' abilities is activated makes no difference.
    pub(in crate::mana) const fn hides_own_kinds(self) -> bool {
        self.mana.is_some()
            || self.recolored == FADED
            || self.recolored & FADED == 0 && self.recolored != 0
    }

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
                recolored: 0,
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
    base: (u64, u8),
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
        base,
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

/// Whether each order of applying `unused` makes the same mana, of an ability with the original amount and kinds in `base`,
/// where any of `candidates`, each its place in `unused` and the product after it, may be first:
/// then its player has nothing to choose.
pub(super) fn makes_the_same<S>(
    base: (u64, u8),
    candidates: &[(usize, Product)],
    unused: &[(Option<S>, Replacement)],
) -> bool {
    let mut made: Option<Product> = None;
    (candidates.iter()).all(|&(first, product)| {
        let remaining = (unused.iter().enumerate())
            .filter_map(|(i, &(_, effect))| (i != first).then_some(effect));
        (outcomes(base, product, remaining).into_iter())
            .all(|way| *made.get_or_insert(way.plain()) == way.plain())
    })
}

/// All distinct products of applying `effects` to `initial` in any order.
pub(super) fn outcomes(
    base: (u64, u8),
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
    product_outcomes(base, initial, &mut groups, &mut seen, &mut products);
    products
}

/// Identical effects are interchangeable, but each instance can still apply once.
fn product_outcomes(
    base: (u64, u8),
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
            && let Some(next) = effect.apply(base, product)
        {
            applied = true;
            groups[i].1 -= 1;
            product_outcomes(base, next, groups, seen, products);
            groups[i].1 += 1;
        }
    }
    if !applied && !products.contains(&product) {
        products.push(product);
    }
}
