// Generated from the card store by `just card header`: notes go below the end marker.
//! Stampede Rider {2}{R}
//! Creature — Satyr, 2/3
//!
//! Trample
//! At the beginning of each combat, if you control a creature with power 4 or greater, this
//! creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft bfbffaf3cd6a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StampedeRider
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::BeginningOfCombat,
        Players::EachPlayer,
    ))
    .only_if(&Condition::Compare(
        Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                power_at_least(4),
            ]),
        }),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
