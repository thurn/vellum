// Generated from the card store by `just card header`: notes go below the end marker.
//! Xantid Swarm {G}
//! Creature — Insect, 0/1
//!
//! Flying
//! Whenever this creature attacks, defending player can't cast spells this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::XantidSwarm
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&for_each_player(
        Players::DefendingPlayer,
        &change_rule(
            &RuleChange {
                players: Players::ThatPlayer,
                what: Governed::CastSpells(Filter::Any),
                when: When::Never,
            },
            Duration::EndOfTurn,
        ),
    ))])
    .card();
