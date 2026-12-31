// Generated from the card store by `just card header`: notes go below the end marker.
//! Misfortune {1}{B}{R}{G}
//! Sorcery
//!
//! An opponent chooses one —
//! • You put a +1/+1 counter on each creature you control and gain 4 life.
//! • You put a -1/-1 counter on each creature that player controls and Misfortune deals 4 damage to
//! that player.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Misfortune
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                add_counters(
                    permanents_controlled_by(&Players::You, creature()),
                    CounterKind::PlusOne,
                    1,
                ),
                gain_life(you(), 4),
            ]),
            &[],
        ),
        Mode::new(
            &sequence(&[
                add_counters(
                    permanents_controlled_by(&Players::ModeChooser, creature()),
                    CounterKind::MinusOne,
                    1,
                ),
                deal_damage_to(Players::ModeChooser, 4),
            ]),
            &[],
        ),
    ]))
    .opponent_chooses_mode()])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MISFORTUNE: &str = Card::Misfortune;

    const LUCK: Scenario = Scenario::setup()
        .battlefield(
            P0,
            &[
                Card::Swamp,
                Card::Mountain,
                Card::Forest,
                Card::Forest,
                Prop::GreenCreature,
            ],
        )
        .battlefield(P1, &[Prop::Flier, Prop::GreenWhiteCreature])
        .hand(P0, &[MISFORTUNE, Prop::ColorlessCreature]);

    pub const SCENARIOS: &[Scenario] = &[
        LUCK.titled("The opponent has Misfortune help its caster")
            .actions(&[
                ME.casts(MISFORTUNE),
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                Resolve,
                ME.pt(Prop::GreenCreature, 3, 3),
                ME.life(24),
                THEM.pt(Prop::Flier, 3, 1),
                THEM.life(20),
            ]),
        LUCK.titled("The opponent takes Misfortune's counters and damage")
            .actions(&[
                ME.casts(MISFORTUNE),
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.pt(Prop::GreenCreature, 2, 2),
                ME.life(20),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                THEM.pt(Prop::GreenWhiteCreature, 2, 2),
                THEM.life(16),
            ]),
    ];
}
