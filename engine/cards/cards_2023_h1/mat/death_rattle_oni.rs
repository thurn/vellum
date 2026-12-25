// Generated from the card store by `just card header`: notes go below the end marker.
//! Death-Rattle Oni {6}{B}
//! Creature — Demon Spirit, 5/4
//!
//! Flash
//! This spell costs {2} less to cast for each creature that died this turn.
//! When this creature enters, destroy all other creatures that were dealt damage this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathRattleOni
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessManaForEach(&(
                mana("{2}"),
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            )),
        ))
        .on_the_stack(),
        when_enters(&destroy(Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::DealtDamageThisTurn,
        ]))))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
