// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunlit Hoplite {1}{W}
//! Creature — Human Soldier, 2/1
//!
//! During your turn, this creature has first strike.
//! This creature gets +1/+0 as long as you control an Elspeth planeswalker.
// End of the generated card header.
// Provisional (unread 8c23d4da4882, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunlitHoplite
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Subtype(Subtype::Elspeth),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
    ])
    .card();
