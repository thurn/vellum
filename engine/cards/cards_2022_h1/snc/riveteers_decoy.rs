// Generated from the card store by `just card header`: notes go below the end marker.
//! Riveteers Decoy {1}{G}
//! Creature — Human Warrior, 3/1
//!
//! This creature must be blocked if able.
//! Blitz {3}{G} (If you cast this spell for its blitz cost, it gains haste and "When this creature
//! dies, draw a card." Sacrifice it at the beginning of the next end step.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiveteersDecoy
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::blitz(),
        Ability::BLITZ_DRAW,
    ])
    .casting(&[CastingOption::Blitz {
        cost: mana("{3}{G}"),
        parts: &[],
    }])
    .card();
