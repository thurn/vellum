// Generated from the card store by `just card header`: notes go below the end marker.
//! Blur of Heroism {2}{W}
//! Enchantment
//!
//! When this enchantment enters, draw a card.
//! You may cast Hero spells as though they had flash.
// End of the generated card header.
// Provisional (unread 606ddfe8ad99, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlurOfHeroism
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Subtype(Subtype::Hero)),
            when: When::AsInstant,
        }),
    ])
    .card();
