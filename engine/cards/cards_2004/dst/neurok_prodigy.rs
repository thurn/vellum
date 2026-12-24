// Generated from the card store by `just card header`: notes go below the end marker.
//! Neurok Prodigy {2}{U}
//! Creature — Human Wizard, 2/1
//!
//! Flying
//! Discard an artifact card: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread e8b3c908c7d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeurokProdigy
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .effect(&return_to_hand(this())),
    ])
    .card();
