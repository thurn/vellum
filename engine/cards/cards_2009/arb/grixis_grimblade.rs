// Generated from the card store by `just card header`: notes go below the end marker.
//! Grixis Grimblade {U/R}{B}
//! Creature — Zombie Warrior, 2/1
//!
//! As long as you control another multicolored permanent, this creature gets +1/+1 and has
//! deathtouch. (Any amount of damage it deals to a creature is enough to destroy that creature.)
// End of the generated card header.
// Provisional (unread d29b412e14c6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrixisGrimblade
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Multicolored,
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::DEATHTOUCH),
        ],
    })])
    .card();
