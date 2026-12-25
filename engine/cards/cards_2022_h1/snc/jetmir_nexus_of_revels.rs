// Generated from the card store by `just card header`: notes go below the end marker.
//! Jetmir, Nexus of Revels {1}{R}{G}{W}
//! Legendary Creature — Cat Demon, 5/4
//!
//! Creatures you control get +1/+0 and have vigilance as long as you control three or more
//! creatures.
//! Creatures you control also get +1/+0 and have trample as long as you control six or more
//! creatures.
//! Creatures you control also get +1/+0 and have double strike as long as you control nine or more
//! creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JetmirNexusOfRevels
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(6),
            )),
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(9),
            )),
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
            ],
        }),
    ])
    .card();
