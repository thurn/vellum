// Generated from the card store by `just card header`: notes go below the end marker.
//! Haze Frog {3}{G}{G}
//! Creature — Frog, 2/1
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, prevent all combat damage that other creatures would deal this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HazeFrog
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&prevent_all_combat_damage(
        Objects::Other(&permanents(creature())),
        PreventSide::By,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FROG: &str = Card::HazeFrog;
    const BEARS: &str = Card::GrizzlyBears;
    const TIM: &str = Card::ProdigalSorcerer;

    const BASE: Scenario = Scenario::setup()
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[FROG])
        .battlefield(P0, &[Card::Forest; 5])
        .battlefield(P1, &[BEARS]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("the Frog deals its own combat damage, and the creature it blocks deals none")
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.casts(FROG),
                Resolve,
                THEM.passes(),
                THEM.attacks_with(BEARS),
                ME.chooses(DecisionKind::Blocker, FROG),
                advance_to(2, TurnStep::EndOfCombat),
                ME.controls(FROG, 1),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
        BASE.titled("a land that becomes a creature after the ability resolved deals no damage")
            .interaction(&[Card::Mutavault])
            .battlefield(P1, &[Card::Mutavault, Card::Forest])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.casts(FROG),
                Resolve,
                Resolve,
                THEM.activates(Card::Mutavault, 1),
                Resolve,
                THEM.passes(),
                THEM.attacks_with(Card::Mutavault),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(20),
            ]),
        BASE.titled("a creature that enters later deals no combat damage")
            .hand(P0, &[FROG, Prop::FlashCreature])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.casts(FROG),
                Resolve,
                Resolve,
                THEM.passes(),
                ME.casts(Prop::FlashCreature),
                THEM.attacks_with(BEARS),
                ME.chooses(DecisionKind::Blocker, Prop::FlashCreature),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::EndOfCombat),
                THEM.controls(BEARS, 1),
                ME.controls(Prop::FlashCreature, 1),
            ]),
        BASE.titled("the shield outlasts the Frog and stops no damage outside combat")
            .interaction(&[Card::LightningBolt, TIM])
            .battlefield(P1, &[BEARS, TIM, Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.casts(FROG),
                Resolve,
                Resolve,
                THEM.casts(Card::LightningBolt),
                THEM.targets(FROG),
                Resolve,
                ME.has(Zone::Graveyard, FROG, 1),
                THEM.activates(TIM, 0),
                THEM.targets_player(ME),
                Resolve,
                ME.life(19),
                THEM.passes(),
                THEM.attacks_with(BEARS),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(19),
            ]),
    ];
}
