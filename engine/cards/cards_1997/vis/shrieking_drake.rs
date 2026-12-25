// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrieking Drake {U}
//! Creature — Drake, 1/1
//!
//! Flying
//! When this creature enters, return a creature you control to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShriekingDrake
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        choose(
            you(),
            cards_in(Zone::Battlefield, &you(), Filter::Types(Types::CREATURE)),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .card();
