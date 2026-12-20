// Generated from the card store by `just card header`: notes go below the end marker.
//! Mortal's Resolve {1}{G}
//! Instant
//!
//! Target creature gets +1/+1 and gains indestructible until end of turn. (Damage and effects that
//! say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft 724cb7d3e191: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MortalsResolve
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
