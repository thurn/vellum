// Generated from the card store by `just card header`: notes go below the end marker.
//! Auriok Sunchaser {1}{W}
//! Creature — Human Soldier, 1/1
//!
//! Metalcraft — As long as you control three or more artifacts, this creature gets +2/+2 and has
//! flying.
// End of the generated card header.
// Provisional (unread ca0e4f4009c5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuriokSunchaser
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::FLYING),
        ],
    })])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
