// Generated from the card store by `just card header`: notes go below the end marker.
//! Speedway Fanatic {1}{R}
//! Creature — Human Pilot, 2/1
//!
//! Haste
//! Whenever this creature crews a Vehicle, that Vehicle gains haste until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpeedwayFanatic
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::crews(vellum_card::Subject::This)).effect(&modify(
            Objects::TriggeredOn,
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FANATIC: &str = Card::SpeedwayFanatic;
    const COPTER: &str = Card::SmugglersCopter;

    pub const SCENARIOS: &[Scenario] = &[
        // The card's ruling: the Vehicle gains haste even if Speedway Fanatic leaves the
        // battlefield before its trigger resolves.
        Scenario::new("Smuggler's Copter gains haste after Speedway Fanatic dies")
            .interaction(&[COPTER, Card::LightningBolt])
            .battlefield(
                P0,
                &[FANATIC, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .hand(P0, &[COPTER, Card::LightningBolt])
            .actions(&[
                ME.casts(COPTER),
                Resolve,
                ME.activates(COPTER, 2),
                stack(2),
                ME.casts(Card::LightningBolt),
                ME.targets(FANATIC),
                stack(3),
                Resolve,
                ME.has(Zone::Graveyard, FANATIC, 1),
                stack(2),
                Resolve,
                Resolve,
                ME.creature(COPTER, true),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(COPTER),
                Resolve,
                ME.no(),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(17),
            ]),
        // Only the creature with the ability crewing triggers it. The Fanatic is tapped, so
        // the other creature crews.
        Scenario::new("Another creature crewing doesn't trigger Speedway Fanatic")
            .interaction(&[COPTER])
            .battlefield(P0, &[COPTER, Prop::Vanilla])
            .permanents(P0, &[Permanent::new(FANATIC).tapped()])
            .actions(&[
                ME.activates(COPTER, 2),
                stack(1),
                Resolve,
                ME.creature(COPTER, true),
                ME.tapped(Prop::Vanilla, 1),
            ]),
        // The haste lasts until end of turn: the opponent who takes the Copter the next turn
        // and crews it can't attack with it, as it hasn't been theirs since their turn began
        // (CR 302.6).
        Scenario::new("The Vehicle's haste from Speedway Fanatic ends with the turn")
            .interaction(&[COPTER])
            .battlefield(P0, &[FANATIC, COPTER])
            .battlefield(P1, &[Card::Island; 4])
            .hand(P1, &[Prop::Thief])
            .library(P0, &[Card::Island; 2])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                ME.activates(COPTER, 2),
                stack(2),
                Resolve,
                Resolve,
                ME.creature(COPTER, true),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                Action::Cast {
                    player: P1,
                    card: Prop::Thief,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                THEM.x(2),
                Resolve,
                Resolve,
                THEM.controls(COPTER, 1),
                THEM.activates(COPTER, 2),
                Resolve,
                THEM.creature(COPTER, true),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacking(COPTER, 0),
            ]),
    ];
}
