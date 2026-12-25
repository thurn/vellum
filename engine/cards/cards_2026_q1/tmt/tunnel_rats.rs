// Generated from the card store by `just card header`: notes go below the end marker.
//! Tunnel Rats {1}{B}
//! Creature — Rat, 2/2
//!
//! {4}{B}: Return this card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (unread c2a6ce48fd49, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::TunnelRats
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{B}")))
        .in_graveyard()
        .effect(&put_onto_battlefield(&PutOnto {
            objects: this(),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .card();
