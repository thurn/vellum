// Generated from the card store by `just card header`: notes go below the end marker.
//! Furnace Punisher {2}{R}
//! Creature — Phyrexian Warrior, 3/3
//!
//! Menace
//! At the beginning of each player's upkeep, this creature deals 2 damage to that player unless
//! they control two or more basic lands.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurnacePunisher
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(&if_then(
            Condition::Compare(
                Amount::Count(&permanents_controlled_by(
                    &Players::ThatPlayer,
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                )),
                Comparison::AtMost,
                Amount::Fixed(1),
            ),
            &deal_damage_to(that_player(), 2),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
