// Generated from the card store by `just card header`: notes go below the end marker.
//! Weapons Trainer {R}{W}
//! Creature — Human Soldier Ally, 3/2
//!
//! Other creatures you control get +1/+0 as long as you control an Equipment.
// End of the generated card header.
// Provisional (unread 8e1b4877113e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeaponsTrainer
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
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
