// Generated from the card store by `just card header`: notes go below the end marker.
//! Channel {G}{G}
//! Sorcery
//!
//! Until end of turn, any time you could activate a mana ability, you may pay 1 life. If you do,
//! add {C}.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Channel
    .abilities(&[Ability::spell().effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::PayLifeForMana {
                life: 1,
                color: ManaColor::Colorless,
            },
            when: When::AsUsual,
        },
        Duration::EndOfTurn,
    ))])
    .card();
