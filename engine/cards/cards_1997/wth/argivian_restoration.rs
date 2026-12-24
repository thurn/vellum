// Generated from the card store by `just card header`: notes go below the end marker.
//! Argivian Restoration {2}{U}{U}
//! Sorcery
//!
//! Return target artifact card from your graveyard to the battlefield.
// End of the generated card header.
// Phase draft eefbe97518bf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArgivianRestoration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
