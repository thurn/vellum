// Generated from the card store by `just card header`: notes go below the end marker.
//! Mesmeric Sliver {3}{U}
//! Creature — Sliver, 2/2
//!
//! All Slivers have "When this permanent enters, you may fateseal 1." (To fateseal 1, its
//! controller looks at the top card of an opponent's library, then they may put that card on the
//! bottom of that library.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may fateseal 1": the opponent is chosen as the ability resolves.
const FATESEAL: Effect = sequence(&[
    choose_value(you(), ChosenKind::Opponent),
    fateseal(you(), Players::Chosen),
]);

pub static CARD: CardDef = Printed::MesmericSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[when_enters(&may(you(), &FATESEAL))])
    .card();
