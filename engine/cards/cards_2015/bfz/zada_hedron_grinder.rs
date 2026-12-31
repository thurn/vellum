// Generated from the card store by `just card header`: notes go below the end marker.
//! Zada, Hedron Grinder {3}{R}
//! Legendary Creature — Goblin Ally, 3/3
//!
//! Whenever you cast an instant or sorcery spell that targets only Zada, copy that spell for each
//! other creature you control that the spell could target. Each copy targets a different one of
//! those creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AIMED_HERE: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        instant_or_sorcery(),
        Filter::Targets {
            what: &Recipients::Permanents(Objects::This),
            only: true,
        },
    ]),
);

static COPY: Effect = Effect::OnStack(StackEffect::CopyTargeting {
    of: Objects::TriggeredOn,
    to: Objects::Other(&permanents(Filter::All(&[
        creature(),
        yours(),
        Filter::CouldBeTargetedBy(&Objects::TriggeredOn),
    ]))),
});

pub static CARD: CardDef = Printed::ZadaHedronGrinder
    .abilities(&[Ability::triggered(&AIMED_HERE).effect(&COPY)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ZADA: &str = Card::ZadaHedronGrinder;
    const LION: &str = Card::SilvercoatLion;
    const ROUSE: &str = Card::RouseTheMob;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Rouse the Mob aimed only at Zada is copied for the other creature")
                .interaction(&[ROUSE])
                .hand(P0, &[ROUSE])
                .battlefield(P0, &[ZADA, LION, Card::Mountain])
                .library(P0, &[Card::Island])
                .library(P1, &[Card::Island])
                .actions(&[
                    ME.casts(ROUSE),
                    ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
                    ME.targets(ZADA),
                    Resolve,
                    Resolve,
                    Resolve,
                    ME.pt(ZADA, 5, 3),
                    ME.pt(LION, 4, 2),
                    ME.has(Zone::Graveyard, ROUSE, 1),
                ]),
        ];
}
