// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of the Forsaken {2}{W}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever a creature attacks enchanted player, its controller gains 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfTheForsaken
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .attacking(Players::Enchanted)
            },
        )
        .effect(&gain_life(controller_of(that_card()), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfTheForsaken;
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Each creature that attacks the enchanted player gains its controller 1 life",
        )
        .battlefield(
            P0,
            &[
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Prop::Vanilla,
                Prop::Flier,
            ],
        )
        .hand(P0, &[CURSE])
        .actions(&[
            ME.casts(CURSE),
            ME.targets_player(THEM),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            ME.attacks_with(Prop::Flier),
            Action::order_trigger(P0, CURSE, 1),
            stack(2),
            Resolve,
            Resolve,
            ME.life(22),
        ]),
        Scenario::new("An attack on the enchanted player's planeswalker gains nothing")
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Prop::Vanilla],
            )
            .battlefield(P1, &[Prop::Planeswalker])
            .hand(P0, &[CURSE])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                stack(0),
                ME.life(20),
            ]),
        Scenario::new("The attacker's controller gains the life, not the Aura's")
            .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[CURSE])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(ME),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                Resolve,
                THEM.life(21),
                ME.life(20),
            ]),
    ];
}
