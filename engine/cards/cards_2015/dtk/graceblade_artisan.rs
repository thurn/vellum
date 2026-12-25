// Generated from the card store by `just card header`: notes go below the end marker.
//! Graceblade Artisan {2}{W}
//! Creature — Human Monk, 2/3
//!
//! This creature gets +2/+2 for each Aura attached to it.
// End of the generated card header.
// Provisional (unread b541bce0df48, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GracebladeArtisan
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
