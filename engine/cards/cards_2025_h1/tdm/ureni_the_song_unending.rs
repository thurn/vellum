// Generated from the card store by `just card header`: notes go below the end marker.
//! Ureni, the Song Unending {5}{G}{U}{R}
//! Legendary Creature — Spirit Dragon, 10/10
//!
//! Flying, protection from white and from black
//! When Ureni enters, it deals X damage divided as you choose among any number of target creatures
//! and/or planeswalkers your opponents control, where X is the number of lands you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{DividedTotal, SpecIx};

const LANDS: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));

pub static CARD: CardDef = Printed::UreniTheSongUnending
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE.union(Colors::BLACK),
            ))],
        }),
        when_enters(&Effect::DealDamage {
            to: Recipients::Permanents(Objects::Target(SpecIx::new(0))),
            amount: Amount::Divided {
                spec: SpecIx::new(0),
                total: DividedTotal::Of(&LANDS),
            },
        })
        .target(
            &TargetSpec::permanent(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
                Filter::Whose(&Players::EachOpponent),
            ]))
            .range(0, u8::MAX),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
