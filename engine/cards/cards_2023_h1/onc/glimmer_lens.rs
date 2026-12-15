// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimmer Lens {1}{W}
//! Artifact — Equipment
//!
//! For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach
//! this to it.)
//! Whenever equipped creature and at least one other creature attack, draw a card.
//! Equip {1}{W}
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::{REBEL, for_mirrodin};

pub static CARD: CardDef = Printed::GlimmerLens
    .abilities(&[
        for_mirrodin(),
        Ability::triggered(&Trigger::attacks_with(
            vellum_card::Subject::AttachedTo,
            Declared::at_least(2),
            Players::You,
        ))
        .effect(&draw(you(), 1)),
        Ability::equip(mana("{1}{W}")),
    ])
    .card()
    .creating(&[&REBEL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    use crate::tokens::REBEL_TOKEN as REBEL;

    const LENS: &str = Card::GlimmerLens;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Glimmer Lens enters with a Rebel and draws a card when it attacks with another creature",
        )
        .hand(P0, &[LENS])
        .battlefield(P0, &[Prop::Vanilla, Card::Plains, Card::Plains])
        .library(P0, &[Card::Plains, Card::Island, Card::Mountain])
        .library(P1, &[Prop::UntargetedSpell])
        .actions(&[
            ME.casts(LENS),
            Resolve,
            Resolve,
            ME.controls(REBEL, 1),
            ME.token_pt(REBEL, 2, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(REBEL),
            ME.attacks_with(Prop::Vanilla),
            advance_to(3, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, Card::Island, 1),
        ]),
        Scenario::new("Glimmer Lens draws nothing when the Rebel attacks alone")
            .hand(P0, &[LENS])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .library(P0, &[Card::Plains, Card::Island, Card::Mountain])
            .library(P1, &[Prop::UntargetedSpell])
            .actions(&[
                ME.casts(LENS),
                Resolve,
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(REBEL),
                advance_to(3, TurnStep::DeclareAttackers),
                stack(0),
                ME.has(Zone::Hand, Card::Island, 0),
            ]),
        Scenario::new(
            "Glimmer Lens draws nothing when equipped to a creature that does not attack",
        )
        .hand(P0, &[LENS])
        .battlefield(
            P0,
            &[Prop::Vanilla, Prop::Flier, Card::Plains, Card::Plains],
        )
        .library(P0, &[Card::Plains, Card::Island, Card::Mountain])
        .library(P1, &[Prop::UntargetedSpell])
        .actions(&[
            ME.casts(LENS),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            ME.attacks_with(Prop::Flier),
            ME.done_attacking(),
            advance_to(3, TurnStep::DeclareAttackers),
            stack(0),
            ME.has(Zone::Hand, Card::Island, 0),
        ]),
        Scenario::new("Equip moves Glimmer Lens from the Rebel token to another creature")
            .hand(P0, &[LENS])
            .battlefield(
                P0,
                &[
                    Prop::Flier,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .library(P0, &[Card::Plains, Card::Island, Card::Mountain])
            .library(P1, &[Prop::UntargetedSpell])
            .actions(&[
                ME.casts(LENS),
                Resolve,
                Resolve,
                ME.activates(LENS, 2),
                ME.targets(Prop::Flier),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Flier),
                ME.attacks_with(REBEL),
                advance_to(3, TurnStep::DeclareAttackers),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 1),
            ]),
        Scenario::new(
            "Glimmer Lens draws a card when the equipped creature attacks with two other creatures",
        )
        .hand(P0, &[LENS])
        .battlefield(
            P0,
            &[Prop::Vanilla, Prop::Flier, Card::Plains, Card::Plains],
        )
        .library(P0, &[Card::Plains, Card::Island, Card::Mountain])
        .library(P1, &[Prop::UntargetedSpell])
        .actions(&[
            ME.casts(LENS),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(REBEL),
            ME.attacks_with(Prop::Vanilla),
            ME.attacks_with(Prop::Flier),
            advance_to(3, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, Card::Island, 1),
        ]),
    ];
}
