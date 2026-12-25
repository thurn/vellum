// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildfire Eternal {3}{R}
//! Creature — Zombie Jackal Cleric, 1/4
//!
//! Afflict 4 (Whenever this creature becomes blocked, defending player loses 4 life.)
//! Whenever this creature attacks and isn't blocked, you may cast an instant or sorcery spell from
//! your hand without paying its mana cost.
// End of the generated card header.
// Provisional (unread 5358bbdb8eed, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildfireEternal
    .abilities(&[
        Ability::afflict(4),
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&may_cast_on(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Any),
            &CastTerms::FREE.spells(&Filter::AnyOf(&[
                Filter::Types(Types::INSTANT),
                Filter::Types(Types::SORCERY),
            ])),
        )),
    ])
    .card();
