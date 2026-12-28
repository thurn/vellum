// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaze of the Gorgon {3}{B/G}
//! Instant
//!
//! ({B/G} can be paid with either {B} or {G}.)
//! Regenerate target creature. At this turn's next end of combat, destroy all creatures that
//! blocked or were blocked by it this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GazeOfTheGorgon
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[regenerate(target()), delay_with(1, target())])),
        Ability::triggered(
            &Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next_this_turn(),
        )
        .effect(&destroy(Objects::BlockedOrWasBlockedByThisTurn(
            &carried_object(),
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GAZE: &str = Card::GazeOfTheGorgon;

    pub const SCENARIOS: &[Scenario] = &[
        // The 0/2 attacker regenerates, and deals no damage to the creature that blocks it.
        Scenario::new("Gaze of the Gorgon destroys what blocked its target before it was cast")
            .battlefield(
                P0,
                &[
                    Prop::ColorlessCreature,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[Prop::Flier, Prop::GreenCreature])
            .hand(P0, &[GAZE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::ColorlessCreature),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                ME.casts(GAZE),
                ME.targets(Prop::ColorlessCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                THEM.controls(Prop::GreenCreature, 1),
                ME.controls(Prop::ColorlessCreature, 1),
            ]),
        Scenario::new("Gaze of the Gorgon destroys what its target blocked though the target left")
            .battlefield(
                P0,
                &[
                    Prop::GreenCreature,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(
                P1,
                &[
                    Prop::Vanilla,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Prop::Removal])
            .hand(P1, &[GAZE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(Prop::GreenCreature),
                ME.passes(),
                THEM.passes(),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                ME.passes(),
                THEM.casts(GAZE),
                THEM.targets(Prop::Vanilla),
                Resolve,
                ME.casts(Prop::Removal),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.life(20),
            ]),
    ];
}
