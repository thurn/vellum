// Generated from the card store by `just card header`: notes go below the end marker.
//! Outlaws' Merriment {1}{R}{W}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, choose one at random. Create a red and white creature token
//! with those characteristics.
//! • 3/1 Human Warrior with trample and haste.
//! • 2/1 Human Cleric with lifelink and haste.
//! • 1/2 Human Rogue with haste and "When this token enters, it deals 1 damage to any target."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Outlaws' Merriment
static WARRIOR: CardDef = Token::HumanWarriorToken
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .card();
static CLERIC: CardDef = Token::HumanClericToken
    .keywords(Keywords::LIFELINK.union(Keywords::HASTE))
    .card();
static ROGUE: CardDef = Token::HumanRogueToken
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();

pub static CARD: CardDef = Printed::OutlawsMerriment
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).choosing(
            &Modal::choose_one_at_random(&[
                Mode::new(&create_tokens(you(), &WARRIOR, 1), &[]),
                Mode::new(&create_tokens(you(), &CLERIC, 1), &[]),
                Mode::new(&create_tokens(you(), &ROGUE, 1), &[]),
            ]),
        ),
    ])
    .card()
    .creating(&[&WARRIOR, &CLERIC, &ROGUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
