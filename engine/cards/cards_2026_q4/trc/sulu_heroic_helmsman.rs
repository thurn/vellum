// Generated from the card store by `just card header`: notes go below the end marker.
//! Sulu, Heroic Helmsman {1}{W}
//! Legendary Creature — Human Pilot, 2/2
//!
//! Sulu stations Spacecraft and crews Vehicles as though his power were tripled.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuluHeroicHelmsman
    .abilities(&[
        Ability::rule_change(&stations_with_power_times(3)),
        Ability::rule_change(&crews_with(Objects::This, CrewPower::Times(3))).in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SULU: &str = Card::SuluHeroicHelmsman;
    const DAWNSIRE: &str = Card::DawnsireSunstarDreadnought;
    const PLANET: &str = Card::AdagiaWindsweptBastion;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Sulu stations a Spacecraft as though his power were 6")
            .interaction(&[DAWNSIRE])
            .permanents(P0, &[Permanent::new(SULU), Permanent::new(DAWNSIRE)])
            .actions(&[
                ME.activates(DAWNSIRE, 0),
                Resolve,
                ME.counters(DAWNSIRE, CounterKind::Charge, 6),
            ]),
        Scenario::new("Sulu stations a Planet, which is no Spacecraft, with its power")
            .interaction(&[PLANET])
            .permanents(P0, &[Permanent::new(SULU), Permanent::new(PLANET)])
            .actions(&[
                ME.activates(PLANET, 2),
                Resolve,
                ME.counters(PLANET, CounterKind::Charge, 2),
            ]),
    ];
}
