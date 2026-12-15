// Generated from the card store by `just card header`: notes go below the end marker.
//! Gryff Rider {2}{W}
//! Creature — Human Knight, 2/1
//!
//! Flying
//! Training (Whenever this creature attacks with another creature with greater power, put a +1/+1
//! counter on this creature.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GryffRider
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::TRAINING])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RIDER: &str = Card::GryffRider;
    const GREATER: &str = Prop::GreenWhiteCreature;
    const EQUAL: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Gryff Rider trains when it attacks with a 3/3")
            .battlefield(P0, &[RIDER, GREATER])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RIDER),
                ME.attacks_with(GREATER),
                advance_to(1, TurnStep::DeclareAttackers),
                stack(1),
                Resolve,
                ME.counters(RIDER, CounterKind::PlusOne, 1),
            ]),
        Scenario::new(
            "Gryff Rider does not train when an equal-power attacker is pumped after declaration",
        )
        .interaction(&[Card::GiantGrowth])
        .battlefield(P0, &[RIDER, EQUAL, Card::Forest])
        .hand(P0, &[Card::GiantGrowth])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RIDER),
            ME.attacks_with(EQUAL),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(0),
            ME.casts(Card::GiantGrowth),
            ME.targets(EQUAL),
            Resolve,
            ME.pt(EQUAL, 5, 5),
            ME.counters(RIDER, CounterKind::PlusOne, 0),
        ]),
        Scenario::new("Gryff Rider trains even when its fellow attacker shrinks in response")
            .interaction(&[Card::ViciousOffering])
            .battlefield(P0, &[RIDER, GREATER])
            .battlefield(P1, &[Card::Swamp, Card::Swamp])
            .hand(P1, &[Card::ViciousOffering])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(RIDER),
                ME.attacks_with(GREATER),
                advance_to(1, TurnStep::DeclareAttackers),
                stack(1),
                ME.passes(),
                THEM.casts(Card::ViciousOffering),
                THEM.targets(GREATER),
                advance_to(1, TurnStep::PostcombatMain),
                ME.pt(GREATER, 1, 1),
                ME.counters(RIDER, CounterKind::PlusOne, 1),
                THEM.life(16),
            ]),
    ];
}
