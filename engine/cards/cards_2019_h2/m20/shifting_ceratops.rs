// Generated from the card store by `just card header`: notes go below the end marker.
//! Shifting Ceratops {2}{G}{G}
//! Creature — Dinosaur, 5/4
//!
//! This spell can't be countered.
//! Protection from blue (This creature can't be blocked, targeted, dealt damage, enchanted, or
//! equipped by anything blue.)
//! {G}: This creature gains your choice of reach, trample, or haste until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShiftingCeratops
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLUE,
            ))],
        }),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&modify_by_choice(
            this(),
            &[
                Modification::AddKeywords(Keywords::REACH),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
