// Generated from the card store by `just card header`: notes go below the end marker.
//! Reclamation Specialist {2}{B}
//! Artifact Creature — Borg, 2/2
//!
//! {1}, Sacrifice an artifact creature: Draw a card.
// End of the generated card header.
// Provisional (unread 875381a1e6e9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReclamationSpecialist
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))],
    ))
    .effect(&draw(you(), 1))])
    .card();
