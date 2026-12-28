//! Neighbours of the difference between two amounts.

use vellum_card::Amount;

use super::super::super::{Neighbours, leak};
use super::amounts;

/// Neighbours of [`Amount::AbsoluteDifference`]: one of the two alone, either less the other, and
/// the difference of a neighbour of either.
pub(super) fn apart(a: &'static Amount, b: &'static Amount) -> Neighbours<Amount> {
    // The difference of the greatest and the least of a stat is never negative, so its
    // order says nothing.
    let ordered = matches!((a, b), (Amount::Greatest(..), Amount::Least(..)));
    let mut out = vec![("only the first".to_owned(), *a)];
    if !ordered {
        out.extend([
            (
                "the first less the second".to_owned(),
                Amount::Difference(a, b),
            ),
            (
                "the second less the first".to_owned(),
                Amount::Difference(b, a),
            ),
        ]);
    }
    out.extend(
        (amounts(*a).into_iter()).map(|(name, a)| (name, Amount::AbsoluteDifference(leak(a), b))),
    );
    out.extend(
        (amounts(*b).into_iter()).map(|(name, b)| (name, Amount::AbsoluteDifference(a, leak(b)))),
    );
    out
}

/// Neighbours of [`Amount::Difference`]: the whole of the first, and the difference of a neighbour
/// of either.
pub(super) fn less(from: &'static Amount, less: &'static Amount) -> Neighbours<Amount> {
    let mut out = vec![("the whole of it".to_owned(), *from)];
    out.extend(
        amounts(*from)
            .into_iter()
            .map(|(name, from)| (name, Amount::Difference(leak(from), less))),
    );
    out.extend(
        amounts(*less)
            .into_iter()
            .map(|(name, less)| (name, Amount::Difference(from, leak(less)))),
    );
    out
}
