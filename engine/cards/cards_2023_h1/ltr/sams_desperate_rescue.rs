// Generated from the card store by `just card header`: notes go below the end marker.
//! Sam's Desperate Rescue {B}
//! Sorcery
//!
//! Return target creature card from your graveyard to your hand. The Ring tempts you.
// End of the generated card header.
// Phase draft c3f923c8c559: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamsDesperateRescue
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[return_to_hand(target()), ring_tempts(you())]))])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
