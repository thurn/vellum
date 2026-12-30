//! Mutations of a cost to attack a player that counts something.

use vellum_card::{Amount, Governed, ManaCost};

use super::{Neighbours, leak, operands};

/// The neighbours of "creatures can't attack you unless their controller pays {X} for each": the
/// neighbours of X, a cost of one mana whatever X is, and one that planeswalkers ask too.
pub(super) fn neighbours(amount: &'static Amount) -> Neighbours<Governed> {
    (operands::amounts(*amount).into_iter())
        .map(|(name, amount)| (name, Governed::AttackCostBy(leak(amount))))
        .chain([
            (
                "fixed attack cost 1".to_owned(),
                Governed::AttackCost(ManaCost::generic(1)),
            ),
            (
                "planeswalkers cost too".to_owned(),
                Governed::AttackCostWithPlaneswalkersBy(amount),
            ),
        ])
        .collect()
}
