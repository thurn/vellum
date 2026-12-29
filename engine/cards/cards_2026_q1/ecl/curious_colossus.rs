// Generated from the card store by `just card header`: notes go below the end marker.
//! Curious Colossus {5}{W}{W}
//! Creature — Giant Warrior, 7/7
//!
//! When this creature enters, each creature target opponent controls loses all abilities, becomes a
//! Coward in addition to its other types, and has base power and toughness 1/1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CuriousColossus
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&modify(
            permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
            &[
                Modification::LoseAllAbilities,
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                Modification::AddSubtype(Subtype::Coward),
            ],
            Duration::Indefinite,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
