// Generated from the card store by `just card header`: notes go below the end marker.
//! Eiganjo Free-Riders {3}{W}
//! Creature — Human Soldier, 3/4
//!
//! Flying
//! At the beginning of your upkeep, return a white creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 1adc77321e09, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EiganjoFreeRiders
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose(
                you(),
                cards_in(
                    Zone::Battlefield,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colors(Colors::WHITE),
                    ]),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
