// Generated from the card store by `just card header`: notes go below the end marker.
//! Thopter Spy Network {2}{U}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, if you control an artifact, create a 1/1 colorless Thopter
//! artifact creature token with flying.
//! Whenever one or more artifact creatures you control deal combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread f900e3ee8ab7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thopter Spy Network
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();
const TRIGGER_1: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::ThopterSpyNetwork
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &THOPTER, 1)),
        Ability::triggered(&TRIGGER_1).effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&THOPTER]);
