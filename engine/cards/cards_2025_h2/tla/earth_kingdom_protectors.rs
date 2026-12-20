// Generated from the card store by `just card header`: notes go below the end marker.
//! Earth Kingdom Protectors {W}
//! Creature — Human Soldier Ally, 1/1
//!
//! Vigilance
//! Sacrifice this creature: Another target Ally you control gains indestructible until end of turn.
//! (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft ba2cbcb62fed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthKingdomProtectors
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Ally), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ))])
    .card();
