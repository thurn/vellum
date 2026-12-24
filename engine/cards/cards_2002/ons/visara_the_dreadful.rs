// Generated from the card store by `just card header`: notes go below the end marker.
//! Visara the Dreadful {3}{B}{B}{B}
//! Legendary Creature — Gorgon, 5/5
//!
//! Flying
//! {T}: Destroy target creature. It can't be regenerated.
// End of the generated card header.
// Provisional (unread 8817c65d849e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VisaraTheDreadful
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&destroy_without_regeneration(target()))])
    .card();
