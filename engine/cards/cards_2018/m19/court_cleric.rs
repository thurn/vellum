// Generated from the card store by `just card header`: notes go below the end marker.
//! Court Cleric {W}
//! Creature — Human Cleric, 1/1
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! This creature gets +1/+1 as long as you control an Ajani planeswalker.
// End of the generated card header.
// Provisional (unread a57e9464c139, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CourtCleric
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Ajani),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
