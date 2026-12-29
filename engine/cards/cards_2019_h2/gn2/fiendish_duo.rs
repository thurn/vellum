// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiendish Duo {4}{R}{R}
//! Creature — Devil, 5/5
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! If a source would deal damage to an opponent, it deals double that damage to that player
//! instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiendishDuo
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::replacing(&damage_times(
        &const {
            DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Players(Players::EachOpponent)),
                combat: None,
            }
        },
        2,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
