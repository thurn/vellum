// Generated from the card store by `just card header`: notes go below the end marker.
//! Krumar Initiate {1}{B}
//! Creature — Human Cleric, 2/2
//!
//! {X}{B}, {T}, Pay X life: This creature endures X. Activate only as a sorcery. (Put X +1/+1
//! counters on it or create an X/X white Spirit creature token.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ENDURING_SPIRIT, endure};

pub static CARD: CardDef = Printed::KrumarInitiate
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}{B}"), &[CostPart::TAP, CostPart::LifeX]))
            .as_a_sorcery()
            .effect(&Effect::Keyword(&endure(this(), Amount::X))),
    ])
    .card()
    .creating(&[&ENDURING_SPIRIT]);
