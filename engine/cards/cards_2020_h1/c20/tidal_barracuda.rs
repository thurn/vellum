// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidal Barracuda {3}{U}
//! Creature — Fish, 3/4
//!
//! Any player may cast spells as though they had flash.
//! Your opponents can't cast spells during your turn.
// End of the generated card header.
// Provisional (unread 89b75304ecdd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidalBarracuda
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastSpells(Filter::Any),
            when: When::AsInstant,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastSpells(Filter::Any),
            when: When::Never,
        })
        .only_if(&Condition::TurnOf(Players::You)),
    ])
    .card();
