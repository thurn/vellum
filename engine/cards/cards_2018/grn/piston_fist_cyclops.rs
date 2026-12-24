// Generated from the card store by `just card header`: notes go below the end marker.
//! Piston-Fist Cyclops {1}{U/R}{U/R}
//! Creature — Cyclops, 4/3
//!
//! Defender
//! As long as you've cast an instant or sorcery spell this turn, this creature can attack as though
//! it didn't have defender.
// End of the generated card header.
// Provisional (unread cb7960e473cc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PistonFistCyclops
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(
            &Condition::CastSpellThisTurn(
                Players::You,
                &Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            ),
        ),
    ])
    .card();
