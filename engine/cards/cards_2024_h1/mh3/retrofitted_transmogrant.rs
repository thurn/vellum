// Generated from the card store by `just card header`: notes go below the end marker.
//! Retrofitted Transmogrant {B}
//! Artifact Creature — Zombie, 1/1
//!
//! {3}{B}: Return this card from your graveyard to the battlefield tapped with two +1/+1 counters
//! on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::RetrofittedTransmogrant
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{B}")))
        .in_graveyard()
        .effect(&put_onto_battlefield(&PutOnto {
            objects: this(),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[(CounterKind::PlusOne, Amount::Fixed(2))],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .card();
