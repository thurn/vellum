// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran Motorist {R}{W}
//! Creature — Dwarf Pilot, 3/1
//!
//! When this creature enters, scry 2.
//! Whenever this creature crews a Vehicle, that Vehicle gets +1/+1 until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeteranMotorist
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Ability::triggered(&Trigger::crews(vellum_card::Subject::This)).effect(&modify(
            Objects::TriggeredOn,
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MOTORIST: &str = Card::VeteranMotorist;
    const COPTER: &str = Card::SmugglersCopter;

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling 1: the trigger resolves before the crew ability, and the +1/+1 bonus lasts only
        // until end of turn.
        Scenario::new(
            "Smuggler's Copter gets +1/+1 until end of turn when Veteran Motorist crews it",
        )
        .interaction(&[COPTER, Card::LightningBolt])
        .battlefield(P0, &[MOTORIST, COPTER])
        .battlefield(
            P1,
            &[
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .hand(P1, &[Prop::Thief, Card::LightningBolt, Card::LightningBolt])
        .library(P0, &[Card::Island; 2])
        .library(P1, &[Card::Island; 2])
        .actions(&[
            ME.activates(COPTER, 2),
            stack(2),
            Resolve,
            stack(1),
            ME.creature(COPTER, false),
            Resolve,
            ME.pt(COPTER, 4, 4),
            ME.passes(),
            THEM.casts(Card::LightningBolt),
            THEM.targets(COPTER),
            Resolve,
            ME.has(Zone::Battlefield, COPTER, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(COPTER),
            Resolve,
            ME.no(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(16),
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
            THEM.casts(Card::LightningBolt),
            THEM.targets(COPTER),
            Resolve,
            ME.has(Zone::Graveyard, COPTER, 1),
        ]),
        // Ruling 2: even if Veteran Motorist leaves the battlefield before its trigger resolves,
        // the Vehicle still gets +1/+1 until end of turn.
        Scenario::new("Smuggler's Copter gets +1/+1 after Veteran Motorist dies")
            .interaction(&[COPTER, Card::LightningBolt])
            .battlefield(P0, &[MOTORIST, COPTER, Card::Mountain, Card::Mountain])
            .hand(P0, &[Card::LightningBolt, Card::LightningBolt])
            .actions(&[
                ME.activates(COPTER, 2),
                stack(2),
                ME.casts(Card::LightningBolt),
                ME.targets(MOTORIST),
                stack(3),
                Resolve,
                ME.has(Zone::Graveyard, MOTORIST, 1),
                stack(2),
                Resolve,
                Resolve,
                ME.creature(COPTER, true),
                ME.casts(Card::LightningBolt),
                ME.targets(COPTER),
                Resolve,
                ME.has(Zone::Battlefield, COPTER, 1),
            ]),
        // Only the creature with the ability crewing triggers it.
        Scenario::new("Another creature crewing doesn't trigger Veteran Motorist")
            .interaction(&[COPTER, Card::LightningBolt])
            .battlefield(P0, &[COPTER, Prop::Vanilla, Card::Mountain])
            .permanents(P0, &[Permanent::new(MOTORIST).tapped()])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.activates(COPTER, 2),
                stack(1),
                Resolve,
                ME.creature(COPTER, true),
                ME.casts(Card::LightningBolt),
                ME.targets(COPTER),
                Resolve,
                ME.has(Zone::Graveyard, COPTER, 1),
            ]),
    ];
}
