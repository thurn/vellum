// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Strider {3}{B}
//! Creature — Horror, 6/6
//!
//! This creature gets -1/-1 for each card in your hand.
// End of the generated card header.
// Provisional (unread ae21f43d8f10, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimStrider
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
            &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
            PtSigns::Minus,
        )],
    })])
    .card();
