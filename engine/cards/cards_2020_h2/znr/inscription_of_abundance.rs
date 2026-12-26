// Generated from the card store by `just card header`: notes go below the end marker.
//! Inscription of Abundance {1}{G}
//! Instant
//!
//! Kicker {2}{G}
//! Choose one. If this spell was kicked, choose any number instead.
//! • Put two +1/+1 counters on target creature.
//! • Target player gains X life, where X is the greatest power among creatures they control.
//! • Target creature you control fights target creature you don't control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InscriptionOfAbundance
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .abilities(&[Ability::modal(&Modal::any_if_kicked(&[
        Mode::new(
            &add_counters(target(), CounterKind::PlusOne, 2),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &Effect::GainLife {
                player: target_player(),
                amount: Amount::Greatest(
                    Stat::Power,
                    &permanents_controlled_by(&target_player(), creature()),
                ),
            },
            &[TargetSpec::player()],
        ),
        Mode::new(
            &fight(target(), nth_target(1)),
            &[
                TargetSpec::permanent(Filter::All(&[creature(), yours()])),
                TargetSpec::permanent(Filter::All(&[creature(), Filter::Not(&yours())])),
            ],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::InscriptionOfAbundance;

    const KICKED: Action = Action::Cast {
        player: P0,
        card: SPELL,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };
    const DONE: Action = ME.answers(DecisionKind::Mode, Pick::Pass);

    const fn mode(n: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
    }
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const BASE: Scenario = Scenario::setup()
        // The land in hand keeps a priority in the main phase, before attackers.
        .hand(P0, &[SPELL, Card::Forest])
        .battlefield(
            P0,
            &[
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                BEARS,
            ],
        )
        .battlefield(P1, &[GIANT]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("kicked, all three modes resolve in printed order")
            .actions(&[
                KICKED,
                mode(2),
                mode(0),
                mode(1),
                ME.targets(BEARS),
                ME.targets_player(ME),
                Resolve,
                ME.life(24),
                ME.pt(BEARS, 4, 4),
                THEM.has(Zone::Graveyard, GIANT, 1),
            ]),
        BASE.titled("kicked, no mode may be chosen")
            .actions(&[
                KICKED,
                DONE,
                Resolve,
                ME.has(Zone::Graveyard, SPELL, 1),
                ME.life(20),
                ME.pt(BEARS, 2, 2),
                THEM.controls(GIANT, 1),
            ]),
        BASE.titled("unkicked, exactly one mode is chosen")
            .actions(&[
                ME.casts(SPELL),
                ME.deciding(DecisionKind::Mode, 3),
                mode(0),
                ME.targets(BEARS),
                Resolve,
                ME.pt(BEARS, 4, 4),
                ME.life(20),
            ]),
    ];
}
