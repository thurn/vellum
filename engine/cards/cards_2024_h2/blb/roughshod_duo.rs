// Generated from the card store by `just card header`: notes go below the end marker.
//! Roughshod Duo {2}{R}
//! Creature — Mouse Raccoon, 3/2
//!
//! Trample
//! Whenever you expend 4, target creature you control gets +1/+1 and gains trample until end of
//! turn. (You expend 4 as you spend your fourth total mana to cast spells during a turn.)
// End of the generated card header.
// Phase draft 029fbb2df492: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoughshodDuo
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::expends(Players::You, 4))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
