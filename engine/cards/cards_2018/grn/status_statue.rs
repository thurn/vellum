// Generated from the card store by `just card header`: notes go below the end marker.
//! Status {B/G}
//! Instant
//!
//! Target creature gets +1/+1 and gains deathtouch until end of turn.
//!
//! Statue {2}{B}{G}
//! Instant
//!
//! Destroy target artifact, creature, or enchantment.
// End of the generated card header.
// Phase draft 9732f0a5a03e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::StatusStatue,
    PrintedShape::Status,
    &[
        Printed::Status.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::DEATHTOUCH),
                ],
                Duration::EndOfTurn,
            ),
        )]),
        Printed::Statue.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target()))]),
    ],
);
