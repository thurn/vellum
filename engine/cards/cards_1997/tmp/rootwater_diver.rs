// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootwater Diver {U}
//! Creature — Merfolk, 1/1
//!
//! {T}, Sacrifice this creature: Return target artifact card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 4f27db2986fd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootwaterDiver
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
