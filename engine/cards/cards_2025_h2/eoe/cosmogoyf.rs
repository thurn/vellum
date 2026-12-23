// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosmogoyf {B}{G}
//! Creature — Elemental Lhurgoyf, */1+*
//!
//! Cosmogoyf's power is equal to the number of cards you own in exile and its toughness is equal to
//! that number plus 1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of cards you own in exile".
static EXILED: Amount = Amount::Count(&Objects::All {
    zone: Zone::Exile,
    filter: Filter::Owned(&Players::You),
});

pub static CARD: CardDef = Printed::Cosmogoyf
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&EXILED, &Amount::Plus(1, &EXILED))],
    })])
    .card();
