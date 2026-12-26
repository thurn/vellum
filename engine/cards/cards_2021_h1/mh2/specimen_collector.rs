// Generated from the card store by `just card header`: notes go below the end marker.
//! Specimen Collector {4}{U}
//! Creature — Vedalken Wizard, 2/1
//!
//! When this creature enters, create a 1/1 green Squirrel creature token and a 0/3 blue Crab
//! creature token.
//! When this creature dies, create a token that's a copy of target token you control.
// End of the generated card header.
// Provisional (unread de248885df63, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Specimen Collector
static SQUIRREL: CardDef = Token::SquirrelToken.card();
static CRAB: CardDef = Token::CrabToken.card();

pub static CARD: CardDef = Printed::SpecimenCollector
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &SQUIRREL, 1),
            create_tokens(you(), &CRAB, 1),
        ])),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Whose(&Players::You), Filter::Token]),
            ))
            .effect(&create_copy(you(), target())),
    ])
    .card()
    .creating(&[&SQUIRREL, &CRAB]);
