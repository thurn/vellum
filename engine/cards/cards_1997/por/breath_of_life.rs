// Generated from the card store by `just card header`: notes go below the end marker.
//! Breath of Life {3}{W}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield.
// End of the generated card header.
// Phase draft a7d1906b23c4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreathOfLife
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
