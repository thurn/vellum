// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlesong Berserker {3}{R}
//! Creature — Human Berserker, 3/4
//!
//! Whenever you attack, target creature you control gets +1/+0 and gains menace until end of turn.
//! (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Phase draft d3733ae1dbb4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattlesongBerserker
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
