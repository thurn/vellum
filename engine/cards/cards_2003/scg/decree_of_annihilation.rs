// Generated from the card store by `just card header`: notes go below the end marker.
//! Decree of Annihilation {8}{R}{R}
//! Sorcery
//!
//! Exile all artifacts, creatures, and lands from the battlefield, all cards from all graveyards,
//! and all cards from all hands.
//! Cycling {5}{R}{R} ({5}{R}{R}, Discard this card: Draw a card.)
//! When you cycle this card, destroy all lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DecreeOfAnnihilation
    .abilities(&[
        Ability::spell().effect(&exile(Objects::And(
            &permanents(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
            ])),
            &Objects::And(
                &graveyard_of(&Players::EachPlayer),
                &hand_of(&Players::EachPlayer),
            ),
        ))),
        Ability::cycling(mana("{5}{R}{R}")),
        Ability::when_cycled(&destroy(permanents(Filter::Types(Types::LAND)))),
    ])
    .card();
