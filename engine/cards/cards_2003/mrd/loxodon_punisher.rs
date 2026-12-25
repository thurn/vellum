// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Punisher {3}{W}
//! Creature — Elephant Soldier, 2/2
//!
//! This creature gets +2/+2 for each Equipment attached to it.
// End of the generated card header.
// Provisional (unread 0707b565e75d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoxodonPunisher
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::AttachedTo(&Objects::This),
                ]))),
            ),
            &Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::AttachedTo(&Objects::This),
                ]))),
            ),
            PtSigns::Plus,
        )],
    })])
    .card();
