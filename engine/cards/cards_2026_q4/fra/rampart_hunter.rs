// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampart Hunter {3}{B}
//! Creature — Horror, 3/3
//!
//! Deathtouch
//! When this creature enters, target creature gets +2/+2 and gains deathtouch until end of turn.
// End of the generated card header.
// Phase draft 2f222e10329b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampartHunter
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
