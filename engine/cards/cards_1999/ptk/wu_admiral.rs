// Generated from the card store by `just card header`: notes go below the end marker.
//! Wu Admiral {4}{U}
//! Creature — Human Soldier, 3/3
//!
//! This creature gets +1/+1 as long as an opponent controls an Island.
// End of the generated card header.
// Provisional (unread 1252c4166b71, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WuAdmiral
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Island),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
