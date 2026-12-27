// Generated from the card store by `just card header`: notes go below the end marker.
//! Roaring Primadox {3}{G}
//! Creature — Beast, 4/4
//!
//! At the beginning of your upkeep, return a creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 72cd8e3abd4b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoaringPrimadox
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
