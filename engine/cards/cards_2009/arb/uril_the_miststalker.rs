// Generated from the card store by `just card header`: notes go below the end marker.
//! Uril, the Miststalker {2}{R}{G}{W}
//! Legendary Creature — Beast, 5/5
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Uril gets +2/+2 for each Aura attached to it.
// End of the generated card header.
// Provisional (unread 949ef2c48f6e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrilTheMiststalker
    .keywords(Keywords::HEXPROOF)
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
