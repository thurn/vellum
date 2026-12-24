// Generated from the card store by `just card header`: notes go below the end marker.
//! Gearsmith Prodigy {U}
//! Creature — Human Artificer, 1/2
//!
//! This creature gets +1/+0 as long as you control an artifact.
// End of the generated card header.
// Provisional (unread 8edccc36bd75, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GearsmithProdigy
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
