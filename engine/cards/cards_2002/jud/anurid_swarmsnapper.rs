// Generated from the card store by `just card header`: notes go below the end marker.
//! Anurid Swarmsnapper {2}{G}
//! Creature — Frog Beast, 1/4
//!
//! Reach (This creature can block creatures with flying.)
//! {1}{G}: This creature can block an additional creature this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnuridSwarmsnapper
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BlockAdditional(this(), 1),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
