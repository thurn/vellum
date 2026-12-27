//! Neighbouring values of the [`Amount`]s that read players' unspent mana.

use vellum_card::{Amount, ManaColor, Players};

use super::super::Neighbours;
use super::chooser;

/// `read` of other players than `who` ([`chooser`]).
pub(super) fn read_of(who: Players, read: fn(Players) -> Amount) -> Neighbours<Amount> {
    (chooser(who).into_iter())
        .map(|(name, who)| (name, read(who)))
        .collect()
}

/// Unspent mana of another color, and that of other players than `who`.
pub(super) fn unspent_of(who: Players, color: ManaColor) -> Neighbours<Amount> {
    let other = if color == ManaColor::Blue {
        ManaColor::Green
    } else {
        ManaColor::Blue
    };
    let mut out = vec![(format!("{other:?} mana"), Amount::UnspentManaOf(who, other))];
    out.extend(
        (chooser(who).into_iter()).map(|(name, who)| (name, Amount::UnspentManaOf(who, color))),
    );
    out
}
