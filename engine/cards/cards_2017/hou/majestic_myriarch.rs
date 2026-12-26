// Generated from the card store by `just card header`: notes go below the end marker.
//! Majestic Myriarch {4}{G}
//! Creature — Chimera, */*
//!
//! Majestic Myriarch's power and toughness are each equal to twice the number of creatures you
//! control.
//! At the beginning of each combat, this creature gains flying until end of turn if you control a
//! creature with flying. The same is true for first strike, double strike, deathtouch, haste,
//! hexproof, indestructible, lifelink, menace, reach, trample, and vigilance.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
])));

/// "This creature gains [keyword] until end of turn if you control a creature with [keyword]."
/// A macro, because a `const fn` can't borrow a filter that holds its argument.
macro_rules! gains_if_yours_has {
    ($keyword:ident) => {
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Keywords(Keywords::$keyword),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::$keyword)],
                Duration::EndOfTurn,
            ),
        )
    };
}

pub static CARD: CardDef = Printed::MajesticMyriarch
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Times(2, &CREATURES),
                &Amount::Times(2, &CREATURES),
            )],
        }),
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachPlayer,
        ))
        .effect(&sequence(&[
            gains_if_yours_has!(FLYING),
            gains_if_yours_has!(FIRST_STRIKE),
            gains_if_yours_has!(DOUBLE_STRIKE),
            gains_if_yours_has!(DEATHTOUCH),
            gains_if_yours_has!(HASTE),
            gains_if_yours_has!(HEXPROOF),
            gains_if_yours_has!(INDESTRUCTIBLE),
            gains_if_yours_has!(LIFELINK),
            gains_if_yours_has!(MENACE),
            gains_if_yours_has!(REACH),
            gains_if_yours_has!(TRAMPLE),
            gains_if_yours_has!(VIGILANCE),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
