// Generated from the card store by `just card header`: notes go below the end marker.
//! Canal Dredger {4}
//! Artifact Creature — Construct, 1/5
//!
//! Draft this card face up.
//! Each player passes the last card from each booster pack to a player who drafted a card named
//! Canal Dredger.
//! {T}: Put target card from your graveyard on the bottom of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CanalDredger
    .abilities(&[
        Ability::drafting(&Drafting::FaceUp),
        Ability::drafting(&Drafting::ReceiveLastCards),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Bottom)),
    ])
    .card();
