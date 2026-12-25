// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorned Moloch {2}{R}
//! Creature — Lizard, 2/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! This creature has first strike as long as it's attacking.
// End of the generated card header.
// Provisional (unread 8304d4d6e836, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThornedMoloch
    .abilities(&[
        Ability::prowess(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(this(), Filter::Attacking)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
    ])
    .card();
