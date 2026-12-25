// Generated from the card store by `just card header`: notes go below the end marker.
//! Lumengrid Drake {3}{U}
//! Creature — Drake, 2/2
//!
//! Flying
//! Metalcraft — When this creature enters, if you control three or more artifacts, return target
//! creature to its owner's hand.
// End of the generated card header.
// Provisional (unread a5fd2d5c7d31, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LumengridDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ))
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
