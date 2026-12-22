// Generated from the card store by `just card header`: notes go below the end marker.
//! Parasitic Strix {2}{U}
//! Artifact Creature — Bird, 2/2
//!
//! Flying
//! When this creature enters, if you control a black permanent, target player loses 2 life and you
//! gain 2 life.
// End of the generated card header.
// Phase draft d7042444ae67: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParasiticStrix
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colors(Colors::BLACK),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 2),
            gain_life(you(), 2),
        ]))])
    .card();
