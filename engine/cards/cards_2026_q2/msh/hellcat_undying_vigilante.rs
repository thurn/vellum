// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellcat, Undying Vigilante {G}{G}
//! Legendary Creature — Human Hero, 2/2
//!
//! Haste
//! When Hellcat dies, return her to the battlefield under her owner's control with a +1/+1 counter
//! on her. She loses all abilities and gains haste.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

/// "Return her to the battlefield under her owner's control with a +1/+1 counter on her. She
/// loses all abilities and gains haste."
static RETURNED: PutOnto = PutOnto {
    objects: Objects::TriggeredOnIn(Zone::Graveyard),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
    changed: &[
        Modification::LoseAllAbilities,
        Modification::AddKeywords(Keywords::HASTE),
    ],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::HellcatUndyingVigilante
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&put_onto_battlefield(&RETURNED))])
    .card();
