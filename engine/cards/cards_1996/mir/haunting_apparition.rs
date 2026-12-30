// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunting Apparition {1}{U}{B}
//! Creature — Spirit, 1+*/2
//!
//! Flying
//! As this creature enters, choose an opponent.
//! Haunting Apparition's power is equal to 1 plus the number of green creature cards in the chosen
//! player's graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HauntingApparition
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Plus(
                1,
                &Amount::Count(&Objects::InZoneOf {
                    zone: Zone::Graveyard,
                    players: &Players::Chosen,
                    filter: Filter::All(&[
                        Filter::Colors(Colors::GREEN),
                        Filter::Types(Types::CREATURE),
                    ]),
                }),
            ))],
        }),
    ])
    .card();
