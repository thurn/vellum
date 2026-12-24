// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle Brawler {1}{B}
//! Creature — Orc Warrior, 2/2
//!
//! As long as you control a red or white permanent, this creature gets +1/+0 and has first strike.
// End of the generated card header.
// Provisional (unread 8c9eaa4477aa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleBrawler
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::AnyOf(&[Filter::Colors(Colors::RED), Filter::Colors(Colors::WHITE)]),
                    Filter::Whose(&Players::You),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
    })])
    .card();
