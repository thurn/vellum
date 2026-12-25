// Generated from the card store by `just card header`: notes go below the end marker.
//! Thirsting Bloodlord {2}{B}{B}
//! Creature — Vampire, 3/3
//!
//! Other Vampires you control get +1/+1.
// End of the generated card header.
// Provisional (unread bdaf91a9b74b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThirstingBloodlord
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Vampire),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
