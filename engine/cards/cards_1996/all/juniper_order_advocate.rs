// Generated from the card store by `just card header`: notes go below the end marker.
//! Juniper Order Advocate {2}{W}
//! Creature — Human Knight, 1/2
//!
//! As long as this creature is untapped, green creatures you control get +1/+1.
// End of the generated card header.
// Provisional (unread e1d7b84de388, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JuniperOrderAdvocate
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::GREEN),
        ])),
        condition: Some(Condition::Is(this(), Filter::Not(&Filter::Tapped))),
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
