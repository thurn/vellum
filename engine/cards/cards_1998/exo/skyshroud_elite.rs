// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Elite {G}
//! Creature — Elf, 1/1
//!
//! This creature gets +1/+2 as long as an opponent controls a nonbasic land.
// End of the generated card header.
// Provisional (unread 2e6fdc8ba3fc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudElite
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(1, 2)],
    })])
    .card();
