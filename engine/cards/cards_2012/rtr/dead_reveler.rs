// Generated from the card store by `just card header`: notes go below the end marker.
//! Dead Reveler {2}{B}
//! Creature — Zombie, 2/3
//!
//! Unleash (You may have this creature enter with a +1/+1 counter on it. It can't block as long as
//! it has a +1/+1 counter on it.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadReveler
    .abilities(&[Ability::UNLEASH[0], Ability::UNLEASH[1]])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REVELER: &str = Card::DeadReveler;
    const SWAMPS: &[&str] = &[Card::Swamp; 3];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Dead Reveler with its counter can't block")
            .hand(P0, &[REVELER])
            .battlefield(P0, SWAMPS)
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(REVELER),
                Resolve,
                ME.yes(),
                ME.pt(REVELER, 3, 4),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::GreenCreature),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(18),
            ]),
        Scenario::new("Dead Reveler without the counter blocks")
            .hand(P0, &[REVELER])
            .battlefield(P0, SWAMPS)
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(REVELER),
                Resolve,
                ME.no(),
                ME.pt(REVELER, 2, 3),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::GreenCreature),
                ME.chooses(DecisionKind::Blocker, REVELER),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(20),
                THEM.controls(Prop::GreenCreature, 0),
            ]),
        Scenario::new("Dead Reveler with its counter still attacks")
            .hand(P0, &[REVELER])
            .battlefield(P0, SWAMPS)
            .actions(&[
                ME.casts(REVELER),
                Resolve,
                ME.yes(),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(REVELER),
                advance_to(3, TurnStep::EndOfCombat),
                THEM.life(17),
            ]),
        // Its ruling: any +1/+1 counter keeps it from blocking, not only unleash's.
        Scenario::new("Dead Reveler given a +1/+1 counter by a spell can't block")
            .interaction(&[Card::Battlegrowth])
            .hand(P0, &[Card::Battlegrowth])
            .battlefield(P0, &[REVELER, Card::Forest])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(Card::Battlegrowth),
                ME.targets(REVELER),
                Resolve,
                ME.pt(REVELER, 3, 4),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::GreenCreature),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(18),
            ]),
        // Its ruling: a counter put on it while it blocks doesn't remove it from combat.
        Scenario::new("Dead Reveler keeps blocking after it gets a +1/+1 counter")
            .interaction(&[Card::Battlegrowth])
            .hand(P0, &[Card::Battlegrowth])
            .battlefield(P0, &[REVELER, Card::Forest])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.passes(),
                THEM.attacks_with(Prop::GreenCreature),
                ME.passes(),
                ME.chooses(DecisionKind::Blocker, REVELER),
                ME.casts(Card::Battlegrowth),
                ME.targets(REVELER),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(20),
                THEM.controls(Prop::GreenCreature, 0),
                ME.pt(REVELER, 3, 4),
            ]),
    ];
}
