// Generated from the card store by `just card header`: notes go below the end marker.
//! Trueheart Duelist {1}{W}
//! Creature — Human Warrior, 2/2
//!
//! This creature can block an additional creature each combat.
//! Embalm {2}{W} ({2}{W}, Exile this card from your graveyard: Create a token that's a copy of it,
//! except it's a white Zombie Human Warrior with no mana cost. Embalm only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrueheartDuelist
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAdditional(Objects::This, 1),
            when: When::AsUsual,
        }),
        Ability::embalm(mana("{2}{W}"), 0),
    ])
    .excepts(&[EMBALMED])
    .card();
