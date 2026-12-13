// Generated from the card store by `just card header`: notes go below the end marker.
//! Galvanizing Sawship {5}{R}
//! Artifact — Spacecraft, 6/5
//!
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 3+.)
//! 3+ | Flying, haste
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GalvanizingSawship
    .abilities(&[
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<3>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(5)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::HASTE)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAWSHIP: &str = Card::GalvanizingSawship;

    pub const SCENARIOS: &[Scenario] = &[
        // CR 722.2a: at three charge counters it is also a 6/5 creature with flying and haste,
        // so it attacks the turn it entered; a 3-power creature stations it exactly once.
        Scenario::new("Galvanizing Sawship stationed by a 3-power creature is a 6/5 flier")
            .battlefield(P0, &[SAWSHIP, Prop::Flier])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.creature(SAWSHIP, false),
                ME.activates(SAWSHIP, 0),
                Resolve,
                ME.counters(SAWSHIP, CounterKind::Charge, 3),
                ME.creature(SAWSHIP, true),
                ME.pt(SAWSHIP, 6, 5),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SAWSHIP),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(14),
            ]),
        // Two charge counters are below the threshold: still no creature.
        Scenario::new("Galvanizing Sawship with two charge counters is no creature")
            .permanents(
                P0,
                &[Permanent::new(SAWSHIP).counters(CounterKind::Charge, 2)],
            )
            .actions(&[ME.creature(SAWSHIP, false)]),
    ];
}
