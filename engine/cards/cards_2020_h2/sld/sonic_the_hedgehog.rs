// Generated from the card store by `just card header`: notes go below the end marker.
//! Sonic the Hedgehog {1}{U}{R}{W}
//! Legendary Creature — Hedgehog Warrior, 2/4
//!
//! Haste
//! Gotta Go Fast — Whenever Sonic the Hedgehog attacks, put a +1/+1 counter on each creature you
//! control with flash or haste.
//! Whenever a creature you control with flash or haste is dealt damage, create a tapped Treasure
//! token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "Creature you control with flash or haste".
const FAST: Filter = Filter::All(&[
    creature(),
    yours(),
    Filter::AnyOf(&[
        Filter::Keywords(Keywords::FLASH),
        Filter::Keywords(Keywords::HASTE),
    ]),
]);

pub static CARD: CardDef = Printed::SonicTheHedgehog
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&add_counters(
            permanents(FAST),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&Trigger::is_dealt_damage(
            vellum_card::Subject::A(FAST),
            false,
        ))
        .effect(&create_tapped_tokens(you(), &TREASURE, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Gotta Go Fast")])
    .card()
    .creating(&[&TREASURE]);
