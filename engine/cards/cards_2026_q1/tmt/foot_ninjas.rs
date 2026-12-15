// Generated from the card store by `just card header`: notes go below the end marker.
//! Foot Ninjas {4}{W/B}{W/B}
//! Creature — Human Ninja, 5/5
//!
//! Sneak {3}{W/B} (You may cast this spell for {3}{W/B} if you also return an unblocked attacker
//! you control to hand during the declare blockers step. It enters tapped and attacking.)
//! When this creature enters, you gain 3 life.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FootNinjas
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{3}{W/B}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NINJAS: &str = Card::FootNinjas;
    const BEARS: &str = Prop::GreenCreature;
    const WALKER: &str = Prop::Planeswalker;
    const SNEAK: Action = Action::Cast {
        player: P0,
        card: NINJAS,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Foot Ninjas hits the defending player without triggering exalted again")
            .interaction(&[Card::NobleHierarch])
            .battlefield(
                P0,
                &[BEARS, Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp],
            )
            .permanents(P0, &[Permanent::new(Card::NobleHierarch).sick()])
            .hand(P0, &[NINJAS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::DeclareAttackers),
                stack(1),
                Resolve,
                ME.pt(BEARS, 3, 3),
                advance_to(1, TurnStep::DeclareBlockers),
                SNEAK,
                ME.has(Zone::Hand, BEARS, 1),
                Resolve,
                ME.tapped(NINJAS, 1),
                ME.attacking(NINJAS, 1),
                stack(1),
                Resolve,
                ME.life(23),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(15),
            ]),
        Scenario::new("Foot Ninjas attacks the planeswalker the returned attacker attacked")
            .battlefield(
                P0,
                &[
                    BEARS,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .permanents(
                P1,
                &[Permanent::new(WALKER).counters(CounterKind::Loyalty, 6)],
            )
            .hand(P0, &[NINJAS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.chooses(DecisionKind::AttackTarget, WALKER),
                advance_to(1, TurnStep::DeclareBlockers),
                SNEAK,
                Resolve,
                Resolve,
                advance_to(1, TurnStep::EndOfCombat),
                THEM.has_loyalty(WALKER, 1),
                THEM.life(20),
            ]),
        Scenario::new("Foot Ninjas cannot sneak during the opponent's declare blockers step")
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[Card::Swamp; 4])
            .battlefield(P1, &[BEARS])
            .hand(P0, &[NINJAS, Prop::FlashCreature])
            .actions(&[
                ME.passes(),
                THEM.attacks_with(BEARS),
                advance_to(2, TurnStep::DeclareBlockers),
                THEM.passes(),
                // The flash creature and passing are the only choices.
                ME.deciding(DecisionKind::Priority, 2),
                ME.has(Zone::Hand, NINJAS, 1),
            ]),
    ];
}
