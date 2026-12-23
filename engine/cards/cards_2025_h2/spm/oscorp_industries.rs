// Generated from the card store by `just card header`: notes go below the end marker.
//! Oscorp Industries
//! Land
//!
//! This land enters tapped.
//! When this land enters from a graveyard, you lose 2 life.
//! {T}: Add {U}, {B}, or {R}.
//! Mayhem (You may play this card from your graveyard if you discarded it this turn. Timing rules
//! still apply.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OscorpIndustries
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::of(
            TriggerEvent::EntersFrom(Zone::Graveyard),
            vellum_card::Subject::This,
        ))
        .effect(&lose_life(you(), 2)),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1110,
            amount: 1,
        }),
        Ability::MAYHEM_LAND,
    ])
    .card();
