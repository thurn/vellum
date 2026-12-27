// Generated from the card store by `just card header`: notes go below the end marker.
//! Alhammarret, High Arbiter {5}{U}{U}
//! Legendary Creature — Sphinx, 5/5
//!
//! Flying
//! As Alhammarret enters, each opponent reveals their hand. You choose the name of a nonland card
//! revealed this way.
//! Your opponents can't cast spells with the chosen name (as long as this creature is on the
//! battlefield).
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlhammarretHighArbiter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::name_from_hands_as_enters(&nonland())),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastNamed(Named::Chosen),
            when: When::Never,
        }),
    ])
    .card();
