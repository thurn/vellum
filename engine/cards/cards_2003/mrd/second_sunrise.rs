// Generated from the card store by `just card header`: notes go below the end marker.
//! Second Sunrise {1}{W}{W}
//! Instant
//!
//! Each player returns to the battlefield all artifact, creature, enchantment, and land cards in
//! their graveyard that were put there from the battlefield this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecondSunrise
    .abilities(&[
        Ability::spell().effect(&Effect::OwnersPut(&return_to_battlefield(cards_in(
            Zone::Graveyard,
            &each_player(),
            Filter::All(&[
                Filter::Types(
                    Types::ARTIFACT
                        .union(Types::CREATURE)
                        .union(Types::ENCHANTMENT)
                        .union(Types::LAND),
                ),
                Filter::PutIntoGraveyardThisTurn {
                    from: Some(Zone::Battlefield),
                },
            ]),
        )))),
    ])
    .card();
