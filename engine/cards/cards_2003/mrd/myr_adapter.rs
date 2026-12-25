// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Adapter {3}
//! Artifact Creature — Myr, 1/1
//!
//! This creature gets +1/+1 for each Equipment attached to it.
// End of the generated card header.
// Provisional (unread 5fd270356133, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrAdapter
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::AttachedTo(&Objects::This),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::AttachedTo(&Objects::This),
            ]))),
            PtSigns::Plus,
        )],
    })])
    .card();
