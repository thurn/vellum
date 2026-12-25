// Generated from the card store by `just card header`: notes go below the end marker.
//! Time Wipe {2}{W}{W}{U}
//! Sorcery
//!
//! Return a creature you control to its owner's hand, then destroy all creatures.
// End of the generated card header.
// Provisional (unread 869b7db12069, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimeWipe
    .abilities(&[Ability::spell().effect(&sequence(&[
        sequence(&[
            choose(
                you(),
                cards_in(Zone::Battlefield, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
        destroy(permanents(Filter::Types(Types::CREATURE))),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::It)])])
    .card();
