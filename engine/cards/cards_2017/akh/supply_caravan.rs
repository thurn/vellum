// Generated from the card store by `just card header`: notes go below the end marker.
//! Supply Caravan {4}{W}
//! Creature — Camel, 3/5
//!
//! When this creature enters, if you control a tapped creature, create a 1/1 white Warrior creature
//! token with vigilance.
// End of the generated card header.
// Phase draft ed2534ea5088: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Supply Caravan
static WARRIOR: CardDef = Token::WarriorToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::SupplyCaravan
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Tapped,
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&create_tokens(you(), &WARRIOR, 1))])
    .card()
    .creating(&[&WARRIOR]);
