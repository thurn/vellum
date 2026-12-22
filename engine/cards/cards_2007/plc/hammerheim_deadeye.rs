// Generated from the card store by `just card header`: notes go below the end marker.
//! Hammerheim Deadeye {3}{R}
//! Creature — Giant Warrior, 3/3
//!
//! Echo {5}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters, destroy target creature with flying.
// End of the generated card header.
// Phase draft 18bdcb8f50b6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HammerheimDeadeye
    .abilities(&[
        Ability::echo(mana("{5}{R}")),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
