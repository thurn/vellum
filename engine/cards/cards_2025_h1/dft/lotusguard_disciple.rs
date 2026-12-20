// Generated from the card store by `just card header`: notes go below the end marker.
//! Lotusguard Disciple {2}{W}
//! Creature — Bird Cleric, 2/2
//!
//! Flying
//! When this creature enters, target creature or Vehicle gains lifelink and indestructible until
//! end of turn.
// End of the generated card header.
// Phase draft 7ab25f7511db: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LotusguardDisciple
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Vehicle),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(
                Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
