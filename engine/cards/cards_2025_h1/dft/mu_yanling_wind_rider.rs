// Generated from the card store by `just card header`: notes go below the end marker.
//! Mu Yanling, Wind Rider {2}{U}{U}
//! Legendary Creature — Human Wizard Pilot, 2/4
//!
//! When Mu Yanling enters, create a 3/2 colorless Vehicle artifact token with crew 1.
//! Vehicles you control have flying.
//! Whenever one or more creatures you control with flying deal combat damage to a player, draw a
//! card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static VEHICLE: CardDef = Token::VehicleToken.abilities(&[Ability::crew(1)]).card();

const FLIERS_CONNECT: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Keywords(Keywords::FLYING),
    ]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::MuYanlingWindRider
    .abilities(&[
        when_enters(&create_tokens(you(), &VEHICLE, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Vehicle),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::triggered(&FLIERS_CONNECT).effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&VEHICLE]);
