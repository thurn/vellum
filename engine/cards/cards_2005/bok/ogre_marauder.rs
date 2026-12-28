// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre Marauder {1}{B}{B}
//! Creature — Ogre Warrior, 3/1
//!
//! Whenever this creature attacks, it gains "this creature can't be blocked" until end of turn
//! unless defending player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OgreMarauder
    .abilities(&[whenever_attacks(&unless(
        &modify(this(), &[Modification::grant(0)], Duration::EndOfTurn),
        defending_player(),
        Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))]),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::Name)])])
    .grants(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
