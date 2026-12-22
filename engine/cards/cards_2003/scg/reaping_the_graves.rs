// Generated from the card store by `just card header`: notes go below the end marker.
//! Reaping the Graves {2}{B}
//! Instant
//!
//! Return target creature card from your graveyard to your hand.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose
//! new targets for the copies.)
// End of the generated card header.
// Phase draft 463ea8e4ed27: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReapingTheGraves
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::storm(),
    ])
    .card();
