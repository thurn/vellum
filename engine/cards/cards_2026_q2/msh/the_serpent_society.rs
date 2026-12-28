// Generated from the card store by `just card header`: notes go below the end marker.
//! The Serpent Society {1}{B}{G}
//! Legendary Creature — Human Snake Villain, 3/4
//!
//! Deathtouch
//! Ward—Get five poison counters. (A player with ten or more poison counters loses the game.)
//! Whenever another creature you control with deathtouch dies, each opponent sacrifices a nontoken
//! creature of their choice.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Keywords(Keywords::DEATHTOUCH),
    ])),
);

pub static CARD: CardDef = Printed::TheSerpentSociety
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::ward(Cost::part(&CostPart::GetPoison(5))),
        Ability::triggered(&TRIGGER_0).effect(&sacrifice_chosen(
            each_opponent(),
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SOCIETY: &str = Card::TheSerpentSociety;
    const BOLT: &str = Card::LightningBolt;
    const VORINCLEX: &str = Card::VorinclexMonstrousRaider;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The Serpent Society's ward is paid with five poison counters")
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SOCIETY])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets(SOCIETY),
                Resolve,
                THEM.yes(),
                Resolve,
                THEM.player_counters(CounterKind::Poison, 5),
                ME.controls(SOCIETY, 1),
            ]),
        // The player paying puts the counters, so an opposing Vorinclex halves them.
        Scenario::new("The Serpent Society's poison is put by the player who pays it")
            .interaction(&[BOLT, VORINCLEX])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SOCIETY, VORINCLEX])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets(SOCIETY),
                Resolve,
                THEM.yes(),
                Resolve,
                THEM.player_counters(CounterKind::Poison, 2),
            ]),
        Scenario::new("The Serpent Society counters a spell whose controller takes no poison")
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SOCIETY])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets(SOCIETY),
                Resolve,
                THEM.no(),
                THEM.player_counters(CounterKind::Poison, 0),
                THEM.has(Zone::Graveyard, BOLT, 1),
                ME.controls(SOCIETY, 1),
            ]),
    ];
}
