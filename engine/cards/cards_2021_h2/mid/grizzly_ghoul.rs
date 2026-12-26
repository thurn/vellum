// Generated from the card store by `just card header`: notes go below the end marker.
//! Grizzly Ghoul {2}{B}{G}
//! Creature — Zombie Bear, 4/3
//!
//! Trample
//! This creature enters with a +1/+1 counter on it for each creature that died this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrizzlyGhoul
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GHOUL: &str = Card::GrizzlyGhoul;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Grizzly Ghoul counts the creatures that died under either player's control",
    )
    .interaction(&[Card::LightningBolt])
    .battlefield(
        P0,
        &[
            Card::Mountain,
            Card::Mountain,
            Card::Swamp,
            Card::Swamp,
            Card::Forest,
            Card::Forest,
            Prop::Vanilla,
        ],
    )
    .battlefield(P1, &[Prop::Flier])
    .hand(P0, &[Card::LightningBolt, Card::LightningBolt, GHOUL])
    .actions(&[
        ME.casts(Card::LightningBolt),
        ME.targets(Prop::Vanilla),
        Resolve,
        ME.casts(Card::LightningBolt),
        ME.targets(Prop::Flier),
        Resolve,
        ME.casts(GHOUL),
        Resolve,
        ME.counters(GHOUL, CounterKind::PlusOne, 2),
    ])];
}
