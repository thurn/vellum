//! Neighbouring values of the greatest and the least of a stat among objects.

use vellum_card::{Amount, Objects, Stat};

use super::super::super::{Neighbours, leak};
use super::counted_objects;

/// Another stat of the same objects, and the same stat of others. `of` is [`Amount::Greatest`] or
/// [`Amount::Least`].
pub(super) fn among(
    stat: Stat,
    which: &'static Objects,
    of: fn(Stat, &'static Objects) -> Amount,
) -> Neighbours<Amount> {
    let word = match of(stat, which) {
        Amount::Least(..) => "least",
        _ => "greatest",
    };
    let mut out: Neighbours<Amount> = [Stat::Power, Stat::Toughness, Stat::ManaValue]
        .into_iter()
        .filter(|&other| other != stat)
        .map(|other| (format!("{word} {other:?}"), of(other, which)))
        .collect();
    out.extend(
        counted_objects(*which)
            .into_iter()
            .map(|(name, which)| (name, of(stat, leak(which)))),
    );
    out
}
