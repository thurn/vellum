// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistcaller {U}
//! Creature — Merfolk Wizard, 1/1
//!
//! Sacrifice this creature: Until end of turn, if a nontoken creature would enter and it wasn't
//! cast, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mistcaller
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&replace_until(
            &Replacement::enters_not_cast(&Filter::All(&[nontoken(), creature()]), Zone::Exile),
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MISTCALLER: &str = Card::Mistcaller;
    const WISP: &str = Card::Flickerwisp;

    pub const SCENARIOS: &[Scenario] = &[
        // Flickerwisp was cast, so it enters. The creature it exiled was not cast as it would
        // return at the end step, whoever owns it.
        Scenario::new("Mistcaller keeps an opponent's flickered creature in exile")
            .interaction(&[WISP])
            .battlefield(P0, &[MISTCALLER, Card::Plains, Card::Plains, Card::Plains])
            .hand(P0, &[WISP])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.activates(MISTCALLER, 0),
                Resolve,
                ME.casts(WISP),
                Resolve,
                ME.controls(WISP, 1),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
            ]),
        Scenario::new("a flickered land returns through Mistcaller's effect")
            .interaction(&[WISP])
            .battlefield(P0, &[MISTCALLER, Card::Plains, Card::Plains, Card::Plains])
            .hand(P0, &[WISP])
            .battlefield(P1, &[Card::Island])
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.activates(MISTCALLER, 0),
                Resolve,
                ME.casts(WISP),
                Resolve,
                ME.targets(Card::Island),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                THEM.controls(Card::Island, 1),
                THEM.has(Zone::Exile, Card::Island, 0),
            ]),
        Scenario::new("creature tokens enter through Mistcaller's effect")
            .interaction(&[Card::RaiseTheAlarm])
            .battlefield(P0, &[MISTCALLER, Card::Plains, Card::Plains])
            .hand(P0, &[Card::RaiseTheAlarm])
            .actions(&[
                ME.activates(MISTCALLER, 0),
                Resolve,
                ME.casts(Card::RaiseTheAlarm),
                Resolve,
                ME.controls("Soldier Token", 2),
            ]),
    ];
}
