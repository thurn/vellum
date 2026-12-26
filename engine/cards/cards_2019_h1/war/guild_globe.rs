// Generated from the card store by `just card header`: notes go below the end marker.
//! Guild Globe {2}
//! Artifact
//!
//! When this artifact enters, draw a card.
//! {2}, {T}, Sacrifice this artifact: Add two mana of different colors.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuildGlobe
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::mana_of(
            Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]),
            &[Term::different_colors(2)],
        ),
    ])
    .card();
