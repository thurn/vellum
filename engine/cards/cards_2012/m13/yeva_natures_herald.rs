// Generated from the card store by `just card header`: notes go below the end marker.
//! Yeva, Nature's Herald {2}{G}{G}
//! Legendary Creature — Elf Shaman, 4/4
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! You may cast green creature spells as though they had flash.
// End of the generated card header.
// Provisional (unread 345add84bcf5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YevaNaturesHerald
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastSpells(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::GREEN),
        ])),
        when: When::AsInstant,
    })])
    .card();
