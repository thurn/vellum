// Generated from the card store by `just card header`: notes go below the end marker.
//! Species Gorger {3}{G}{U}
//! Creature — Frog Beast, 6/6
//!
//! At the beginning of your upkeep, return a creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 06deeca7d72d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpeciesGorger
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose(
                you(),
                cards_in(Zone::Battlefield, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
