// Generated from the card store by `just card header`: notes go below the end marker.
//! Iona's Judgment {4}{W}
//! Sorcery
//!
//! Exile target creature or enchantment.
// End of the generated card header.
// Phase draft a7cf3df59ba0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IonasJudgment
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
