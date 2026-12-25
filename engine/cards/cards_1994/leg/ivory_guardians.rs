// Generated from the card store by `just card header`: notes go below the end marker.
//! Ivory Guardians {4}{W}{W}
//! Creature — Giant Cleric, 3/3
//!
//! Protection from red
//! Creatures named Ivory Guardians get +1/+1 as long as an opponent controls a nontoken red
//! permanent.
// End of the generated card header.
// Provisional (unread 1c6361719cc4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IvoryGuardians
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Named("Ivory Guardians"),
            ])),
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Not(&Filter::Token),
                        Filter::Whose(&Players::EachOpponent),
                        Filter::Colors(Colors::RED),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
