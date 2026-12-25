// Generated from the card store by `just card header`: notes go below the end marker.
//! Commander's Sphere {3}
//! Artifact
//!
//! {T}: Add one mana of any color in your commander's color identity.
//! Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread 9283e083ef1d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommandersSphere
    .abilities(&[
        Ability::mana_of(Cost::TAP, &[Term::commander_identity(1)]),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
