// Generated from the card store by `just card header`: notes go below the end marker.
//! Capricious Efreet {4}{R}{R}
//! Creature — Efreet, 6/4
//!
//! At the beginning of your upkeep, choose target nonland permanent you control and up to two
//! target nonland permanents you don't control. Destroy one of them at random.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapriciousEfreet
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[nonland(), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::permanent(Filter::All(&[
                    nonland(),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]))
                .range(0, 2),
            ])
            .effect(&sequence(&[
                Effect::ChooseAtRandom(Objects::And(&target(), &nth_target(1))),
                destroy(those()),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EFREET: &str = Card::CapriciousEfreet;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const UNSUMMON: &str = Card::Unsummon;

    pub const SCENARIOS: &[Scenario] = &[
        // Both permanents the opponent controls leave in response, so the choice at random is
        // made from the Efreet alone.
        Scenario::new("the random choice is made among the targets that are still legal")
            .interaction(&[UNSUMMON])
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[EFREET])
            .battlefield(P1, &[BEARS, GIANT, Card::Island, Card::Island])
            .hand(P1, &[UNSUMMON, UNSUMMON])
            .actions(&[
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.target_count(2),
                ME.targets(BEARS),
                THEM.casts(UNSUMMON),
                THEM.targets(BEARS),
                Resolve,
                ME.passes(),
                THEM.casts(UNSUMMON),
                THEM.targets(GIANT),
                Resolve,
                ME.has(Zone::Graveyard, EFREET, 1),
                THEM.has(Zone::Hand, BEARS, 1),
                THEM.has(Zone::Hand, GIANT, 1),
            ]),
    ];
}
