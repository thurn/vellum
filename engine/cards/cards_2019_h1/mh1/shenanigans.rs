// Generated from the card store by `just card header`: notes go below the end marker.
//! Shenanigans {1}{R}
//! Sorcery
//!
//! Destroy target artifact.
//! Dredge 1 (If you would draw a card, you may mill a card instead. If you do, return this card
//! from your graveyard to your hand.)
// End of the generated card header.
// Phase draft 364aff448574: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shenanigans
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target())),
        Ability::replacing(&Replacement::dredge(1)),
    ])
    .card();
