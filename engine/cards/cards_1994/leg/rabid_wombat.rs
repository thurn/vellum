// Generated from the card store by `just card header`: notes go below the end marker.
//! Rabid Wombat {2}{G}{G}
//! Creature — Wombat, 0/1
//!
//! Vigilance
//! This creature gets +2/+2 for each Aura attached to it.
// End of the generated card header.
// Provisional (unread 946a26c26a6a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RabidWombat
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Aura),
                    Filter::AttachedTo(&Objects::This),
                ]))),
            ),
            &Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Aura),
                    Filter::AttachedTo(&Objects::This),
                ]))),
            ),
            PtSigns::Plus,
        )],
    })])
    .card();
