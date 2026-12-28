// Generated from the card store by `just card header`: notes go below the end marker.
//! Emergency Phytomedic {G/W}
//! Creature — Dryad Cleric, 1/1
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Seed Suture {G/W}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature. You gain 1 life.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::EmergencyPhytomedicSeedSuture,
    PrintedShape::EmergencyPhytomedic,
    &[
        Printed::EmergencyPhytomedic
            .abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::SeedSuture.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                gain_life(you(), 1),
            ]),
        )]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::EmergencyPhytomedicSeedSuture;
    const MEDIC: &str = "Emergency Phytomedic";
    const SUTURE: &str = "Seed Suture";
    const OTHER: &str = Prop::Vanilla;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Emergency Phytomedic puts Seed Suture's counter on another creature")
        .hand(P0, &[SELF])
        .battlefield(P0, &[FOREST, FOREST, OTHER])
        .actions(&[
            ME.casts(MEDIC),
            Resolve,
            ME.casts_face(SUTURE, FaceIx::BACK),
            ME.targets(OTHER),
            Resolve,
            ME.has(Zone::Exile, SUTURE, 0),
            ME.counters(OTHER, CounterKind::PlusOne, 1),
            ME.pt(MEDIC, 1, 1),
            ME.life(21),
        ])];
}
