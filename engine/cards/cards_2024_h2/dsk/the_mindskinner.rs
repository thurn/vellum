// Generated from the card store by `just card header`: notes go below the end marker.
//! The Mindskinner {U}{U}{U}
//! Legendary Enchantment Creature — Nightmare, 10/1
//!
//! The Mindskinner can't be blocked.
//! If a source you control would deal damage to an opponent, prevent that damage and each opponent
//! mills that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DamageMatch, Recipients};

static YOURS_TO_AN_OPPONENT: DamageMatch = DamageMatch {
    source: yours(),
    to: Some(Recipients::Players(Players::EachOpponent)),
    combat: None,
};

pub static CARD: CardDef = Printed::TheMindskinner
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement::prevents_damage_to_mill(
            &YOURS_TO_AN_OPPONENT,
            Players::EachOpponent,
        )),
    ])
    .card();
