// Generated from the card store by `just card header`: notes go below the end marker.
//! Leapfrog {2}{U}
//! Creature — Frog, 3/1
//!
//! This creature has flying as long as you've cast an instant or sorcery spell this turn.
// End of the generated card header.
// Provisional (unread 0e96bbbc49b8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Leapfrog
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::CastSpellThisTurn(
            Players::You,
            &Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        )),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
