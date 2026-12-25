// Generated from the card store by `just card header`: notes go below the end marker.
//! Beasts of Bogardan {4}{R}
//! Creature — Beast, 3/3
//!
//! Protection from red
//! This creature gets +1/+1 as long as an opponent controls a nontoken white permanent.
// End of the generated card header.
// Provisional (unread cb59282ddaee, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeastsOfBogardan
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Not(&Filter::Token),
                        Filter::Whose(&Players::EachOpponent),
                        Filter::Colors(Colors::WHITE),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
