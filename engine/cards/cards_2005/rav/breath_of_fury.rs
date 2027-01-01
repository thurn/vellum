// Generated from the card store by `just card header`: notes go below the end marker.
//! Breath of Fury {2}{R}{R}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When enchanted creature deals combat damage to a player, sacrifice it and attach this Aura to a
//! creature you control. If you do, untap all creatures you control and after this phase, there is
//! an additional combat phase.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

const YOUR_CREATURE: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::BreathOfFury
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(YOUR_CREATURE)),
        Ability::triggered(
            &const { Trigger::deals_damage(Subject::AttachedTo, Dealing::Combat, DealtTo::Player) },
        )
        .effect(&sequence(&[
            sacrifice(Objects::TriggeredOn),
            choose(
                you(),
                permanents(YOUR_CREATURE),
                Prompt::new(Purpose::Choose).most(1),
            ),
            attach(this(), those()),
            if_then(
                Condition::Did,
                &sequence(&[
                    Effect::Untap(permanents(YOUR_CREATURE)),
                    Effect::Turn(TurnEffect::AdditionalPhases {
                        after: TurnPhase::Combat,
                        phases: &[TurnPhase::Combat],
                        only: None,
                    }),
                ]),
            ),
        ])),
    ])
    .card();
