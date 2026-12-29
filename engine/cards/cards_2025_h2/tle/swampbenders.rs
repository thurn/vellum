// Generated from the card store by `just card header`: notes go below the end marker.
//! Swampbenders {4}{G}{G}
//! Creature — Human Druid Ally, */*
//!
//! Swampbenders's power and toughness are each equal to the number of Swamps on the battlefield.
//! Lands you control are Swamps in addition to their other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Swampbenders
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Swamp))),
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Swamp))),
            )],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[land(), yours()])),
            condition: None,
            modifications: &[Modification::AddSubtype(Subtype::Swamp)],
        }),
    ])
    .card();
