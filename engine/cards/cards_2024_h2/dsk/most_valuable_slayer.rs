// Generated from the card store by `just card header`: notes go below the end marker.
//! Most Valuable Slayer {3}{R}
//! Creature — Human Warrior, 2/4
//!
//! Whenever you attack, target attacking creature gets +1/+0 and gains first strike until end of
//! turn.
// End of the generated card header.
// Phase draft 32b02685a1c0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MostValuableSlayer
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
