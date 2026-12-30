// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrouded Serpent {4}{U}{U}{U}
//! Creature — Serpent, 4/4
//!
//! Whenever this creature attacks, defending player may pay {4}. If that player doesn't, this
//! creature can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShroudedSerpent
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&unless_pays(
        &change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
        defending_player(),
        mana("{4}"),
    ))])
    .card();
