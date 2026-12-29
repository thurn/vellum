// Generated from the card store by `just card header`: notes go below the end marker.
//! Gatta and Luzzu {2}{W}
//! Legendary Creature — Human Soldier, 1/1
//!
//! Flash
//! When Gatta and Luzzu enters, choose target creature you control. If damage would be dealt to
//! that creature this turn, prevent that damage and put that many +1/+1 counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GattaAndLuzzu
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&prevent_damage(
        Recipients::Permanents(target()),
        Prevention::AllThen(vellum_card::Follow::CountersOfDamage(CounterKind::PlusOne)),
        None,
        PreventSide::To,
        false,
    ))
    .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GATTA: &str = Card::GattaAndLuzzu;
    const BEAR: &str = Prop::GreenCreature;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Gatta and Luzzu prevents damage and puts that many +1/+1 counters on target",
    )
    .interaction(&[BOLT])
    .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains, BEAR])
    .hand(P0, &[GATTA])
    .battlefield(P1, &[Card::Mountain])
    .hand(P1, &[BOLT])
    .library(P0, &[Card::Plains])
    .library(P1, &[Card::Mountain])
    .actions(&[
        ME.casts(GATTA),
        Resolve,
        ME.targets(BEAR),
        Resolve,
        ME.passes(),
        THEM.casts(BOLT),
        THEM.targets(BEAR),
        ME.controls(BEAR, 1),
        ME.counters(BEAR, CounterKind::PlusOne, 3),
    ])];
}
