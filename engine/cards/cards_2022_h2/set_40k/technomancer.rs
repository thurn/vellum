// Generated from the card store by `just card header`: notes go below the end marker.
//! Technomancer {5}{B}{B}
//! Artifact Creature — Necron Wizard, 5/1
//!
//! When this creature enters, mill three cards, then return any number of artifact creature cards
//! with total mana value 6 or less from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Technomancer
    .abilities(&[when_enters(&sequence(&[
        mill(you(), 3),
        choose_up_to_total(
            you(),
            cards_in(
                Zone::Graveyard,
                &you(),
                Filter::All(&[Filter::Types(Types::ARTIFACT), creature()]),
            ),
            u8::MAX,
            (Stat::ManaValue, &Amount::Fixed(6)),
            Prompt::new(Purpose::Choose).places(Place::Battlefield, Place::None),
        ),
        return_to_battlefield(those()),
    ]))])
    .card();
