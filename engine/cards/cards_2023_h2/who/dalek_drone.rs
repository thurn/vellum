// Generated from the card store by `just card header`: notes go below the end marker.
//! Dalek Drone {3}{B}{B}
//! Artifact Creature — Dalek, 3/3
//!
//! Flying, menace
//! Exterminate! — When this creature enters, destroy target creature an opponent controls. That
//! player loses 3 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DalekDrone
    .keywords(Keywords::FLYING.union(Keywords::MENACE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            lose_life(controller_of(target()), 3),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Exterminate!")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the controller of a stolen creature loses the life, not its owner")
                .interaction(&[Card::ControlMagic])
                .at(2, P1, TurnStep::PrecombatMain)
                .hand(P1, &[Card::ControlMagic])
                .battlefield(P1, &[Card::Island; 4])
                .hand(P0, &[Card::DalekDrone])
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Prop::Vanilla,
                    ],
                )
                .library(P0, &[Card::Swamp; 3])
                .actions(&[
                    THEM.casts(Card::ControlMagic),
                    Resolve,
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.casts(Card::DalekDrone),
                    Resolve,
                    Resolve,
                    ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                    THEM.life(17),
                    ME.life(20),
                ]),
        ];
}
