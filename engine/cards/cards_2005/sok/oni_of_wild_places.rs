// Generated from the card store by `just card header`: notes go below the end marker.
//! Oni of Wild Places {5}{R}
//! Creature — Demon Spirit, 6/5
//!
//! Haste
//! At the beginning of your upkeep, return a red creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread d7fb811c47ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OniOfWildPlaces
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose(
                you(),
                cards_in(
                    Zone::Battlefield,
                    &you(),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::RED)]),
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
