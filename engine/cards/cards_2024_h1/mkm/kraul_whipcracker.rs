// Generated from the card store by `just card header`: notes go below the end marker.
//! Kraul Whipcracker {B}{G}
//! Creature — Insect Assassin, 3/2
//!
//! Reach
//! When this creature enters, destroy target token an opponent controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KraulWhipcracker
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Whose(&Players::EachOpponent), Filter::Token]),
        ))
        .effect(&destroy(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::TREASURE_TOKEN;

    const WHIPCRACKER: &str = Card::KraulWhipcracker;
    // It makes Treasures, so that the setup may hold one.
    const PILFERER: &str = Card::ImpulsivePilferer;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Kraul Whipcracker destroys an opponent's noncreature token and no token of its controller",
    )
    .interaction(&[PILFERER])
    .hand(P0, &[WHIPCRACKER])
    .battlefield(P0, &[Card::Swamp, Card::Forest])
    .permanents(P0, &[Permanent::token(TREASURE_TOKEN)])
    .battlefield(P1, &[PILFERER])
    .permanents(P1, &[Permanent::token(TREASURE_TOKEN)])
    .library(P0, &[Card::Forest])
    .library(P1, &[Card::Forest])
    .actions(&[
        ME.casts(WHIPCRACKER),
        Resolve,
        Resolve,
        THEM.controls(TREASURE_TOKEN, 0),
        THEM.controls(PILFERER, 1),
        ME.controls(TREASURE_TOKEN, 1),
    ])];
}
