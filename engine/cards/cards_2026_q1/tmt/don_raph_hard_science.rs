// Generated from the card store by `just card header`: notes go below the end marker.
//! Don & Raph, Hard Science {1}{U/R}{U/R}
//! Legendary Creature — Mutant Ninja Turtle, 2/4
//!
//! Menace
//! Whenever Don & Raph attack, the next noncreature spell you cast this turn has affinity for
//! artifacts. (It costs {1} less to cast for each artifact you control.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DonRaphHardScience
    .keywords(Keywords::MENACE)
    .abilities(&[whenever_attacks(&change_rule(
        &RuleChange::spell_costs(
            Players::You,
            noncreature(),
            SpellCost::NextAffinity(&Filter::Types(Types::ARTIFACT)),
        ),
        Duration::EndOfTurn,
    ))])
    .card();
