// Generated from the card store by `just card header`: notes go below the end marker.
//! Sautekh Immortal {2}{B}
//! Artifact Creature — Necron, 2/2
//!
//! Flash
//! Elite Troops — This creature enters with a +1/+1 counter on it for each creature that died this
//! turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SautekhImmortal
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Elite Troops")])
    .card();
