// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempest Djinn {U}{U}{U}
//! Creature — Djinn, 0/4
//!
//! Flying
//! This creature gets +1/+0 for each basic Island you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_ISLANDS_YOU_CONTROL: Objects = permanents(Filter::All(&[
    Filter::Supertypes(Supertypes::BASIC),
    Filter::Subtype(Subtype::Island),
    yours(),
]));

pub static CARD: CardDef = Printed::TempestDjinn
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::plus_pt_by(
            &Amount::Count(&BASIC_ISLANDS_YOU_CONTROL),
            &Amount::Fixed(0),
        )],
    })])
    .card();
