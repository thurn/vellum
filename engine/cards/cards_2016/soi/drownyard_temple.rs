// Generated from the card store by `just card header`: notes go below the end marker.
//! Drownyard Temple
//! Land
//!
//! {T}: Add {C}.
//! {3}: Return this card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (unread 32a98d9e61d8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::DrownyardTemple
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{3}")))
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
            })),
    ])
    .card();
