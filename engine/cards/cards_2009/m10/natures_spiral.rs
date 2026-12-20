// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Spiral {1}{G}
//! Sorcery
//!
//! Return target permanent card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 280827120cd4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesSpiral
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
