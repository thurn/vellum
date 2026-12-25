// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Lorwyn {4}{B}{G}
//! Battle — Siege, defense 5
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, destroy target non-Elf creature an opponent controls with power X or
//! less, where X is the number of lands you control.
//!
//! Winnowing Forces
//! Creature — Elf Warrior, */*
//!
//! Winnowing Forces's power and toughness are each equal to the number of lands you control.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfLorwyn,
    PrintedShape::InvasionOfLorwyn,
    &[
        Printed::InvasionOfLorwyn.abilities(&[
            Ability::siege(),
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        creature(),
                        Filter::Not(&Filter::Subtype(Subtype::Elf)),
                        Filter::Whose(&Players::EachOpponent),
                        Filter::stat(Stat::Power, Comparison::AtMost, StatValue::Amount(&LANDS)),
                    ]),
                ))
                .effect(&destroy(target())),
        ]),
        Printed::WinnowingForces.abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&LANDS, &LANDS)],
        })]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
