// Generated from the card store by `just card header`: notes go below the end marker.
//! Jin-Gitaxias, Progress Tyrant {5}{U}{U}
//! Legendary Creature — Phyrexian Praetor, 5/5
//!
//! Whenever you cast an artifact, instant, or sorcery spell, copy that spell. You may choose new
//! targets for the copy. This ability triggers only once each turn. (A copy of a permanent spell
//! becomes a token.)
//! Whenever an opponent casts an artifact, instant, or sorcery spell, counter that spell. This
//! ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread 0db8298863d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JinGitaxiasProgressTyrant
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::casts(
                    Players::You,
                    Filter::Types(Types::ARTIFACT.union(Types::INSTANT).union(Types::SORCERY)),
                )
            },
        )
        .triggers_once_each_turn()
        .effect(&copy_spell(Objects::TriggeredOn)),
        Ability::triggered(
            &const {
                Trigger::casts(
                    Players::EachOpponent,
                    Filter::Types(Types::ARTIFACT.union(Types::INSTANT).union(Types::SORCERY)),
                )
            },
        )
        .triggers_once_each_turn()
        .effect(&counter(Objects::TriggeredOn)),
    ])
    .card();
