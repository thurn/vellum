// Generated from the card store by `just card header`: notes go below the end marker.
//! Rage-Scarred Berserker {4}{B}
//! Creature — Minotaur Berserker, 5/4
//!
//! When this creature enters, target creature you control gets +1/+0 and gains indestructible until
//! end of turn. (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread d1682ecf28b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RageScarredBerserker
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
