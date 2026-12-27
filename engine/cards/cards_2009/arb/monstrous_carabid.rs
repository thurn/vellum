// Generated from the card store by `just card header`: notes go below the end marker.
//! Monstrous Carabid {3}{B}{R}
//! Creature — Insect, 4/4
//!
//! This creature attacks each combat if able.
//! Cycling {B/R} ({B/R}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MonstrousCarabid
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::cycling(mana("{B/R}")),
    ])
    .card();
