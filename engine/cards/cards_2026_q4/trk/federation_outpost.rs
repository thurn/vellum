// Generated from the card store by `just card header`: notes go below the end marker.
//! Federation Outpost
//! Land
//!
//! This land enters tapped unless you control two or more other lands.
//! When this land enters untapped, choose one —
//! • You gain 2 life.
//! • Surveil 1.
//! {T}: Add {W}.
// End of the generated card header.
// Provisional (unread 4671f5c42dbc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FederationOutpost
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            2,
            &Filter::Types(Types::LAND),
        )),
        Ability::triggered(&Trigger::ENTERS_UNTAPPED).choosing(&Modal::choose_one(&[
            Mode::new(&gain_life(you(), 2), &[]),
            Mode::new(&surveil(you(), 1), &[]),
        ])),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
    ])
    .card();
