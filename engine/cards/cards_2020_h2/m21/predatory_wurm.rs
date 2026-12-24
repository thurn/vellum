// Generated from the card store by `just card header`: notes go below the end marker.
//! Predatory Wurm {3}{G}
//! Creature — Wurm, 4/4
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! This creature gets +2/+2 as long as you control a Garruk planeswalker.
// End of the generated card header.
// Provisional (unread e33cd2ee50db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PredatoryWurm
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Garruk),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
