// Generated from the card store by `just card header`: notes go below the end marker.
//! Hardened Escort {2}{W}
//! Creature — Human Soldier, 2/4
//!
//! Whenever this creature attacks, another target creature you control gets +1/+0 and gains
//! indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft 0285df2fe9b7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HardenedEscort
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
