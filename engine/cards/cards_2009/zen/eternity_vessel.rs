// Generated from the card store by `just card header`: notes go below the end marker.
//! Eternity Vessel {6}
//! Artifact
//!
//! This artifact enters with X charge counters on it, where X is your life total.
//! Landfall — Whenever a land you control enters, you may have your life total become the number of
//! charge counters on this artifact.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::EternityVessel
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Life(Players::You),
        )),
        Ability::triggered(&TRIGGER_0).landfall().effect(&may(
            you(),
            &set_life(you(), Amount::Counters(Objects::This, CounterKind::Charge)),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VESSEL: &str = Card::EternityVessel;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Eternity Vessel enters with a counter for each life")
            .hand(P0, &[VESSEL])
            .battlefield(P0, &[Card::Forest; 6])
            .life(P0, 13)
            .actions(&[
                ME.casts(VESSEL),
                Resolve,
                ME.counters(VESSEL, CounterKind::Charge, 13),
            ]),
        // CR 107.1b: a negative life total puts no counters on it.
        Scenario::new("Eternity Vessel enters with no counter at a negative life total")
            .hand(P0, &[VESSEL])
            .interaction(&[Card::PlatinumAngel])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::PlatinumAngel,
                ],
            )
            .life(P0, -3)
            .actions(&[
                ME.casts(VESSEL),
                Resolve,
                ME.counters(VESSEL, CounterKind::Charge, 0),
            ]),
        Scenario::new("Eternity Vessel's landfall sets the life total to its counters")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[VESSEL, Card::LightningBolt, Card::Forest])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Mountain,
                ],
            )
            .life(P0, 13)
            .actions(&[
                ME.casts(VESSEL),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets_player(ME),
                Resolve,
                ME.life(10),
                ME.plays(Card::Forest),
                Resolve,
                ME.yes(),
                ME.life(13),
            ]),
    ];
}
