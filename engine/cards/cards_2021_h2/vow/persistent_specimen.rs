// Generated from the card store by `just card header`: notes go below the end marker.
//! Persistent Specimen {B}
//! Creature — Skeleton, 1/1
//!
//! {2}{B}: Return this card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (unread db8ad3dbd32c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::PersistentSpecimen
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}")))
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
