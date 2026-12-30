// Generated from the card store by `just card header`: notes go below the end marker.
//! Ever-Watching Threshold {2}{U}
//! Enchantment
//!
//! Whenever an opponent attacks, if they attacked you and/or a planeswalker you control, draw a
//! card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever an opponent attacks, if they attacked you and/or a planeswalker you control." Whom an
/// opponent attacked is settled as attackers are declared and never changes, so the "if" is always
/// still true as the ability resolves, even once every attacker has left combat. It is part of the
/// event here, so it is not asked again.
static ATTACKS_YOU_OR_YOURS: Trigger = Trigger::attack_with(
    Players::EachOpponent,
    Filter::AttackingYouOrYourPlaneswalkers,
    Declared::ANY,
);

pub static CARD: CardDef = Printed::EverWatchingThreshold
    .abilities(&[Ability::triggered(&ATTACKS_YOU_OR_YOURS).effect(&draw(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn attacks(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    /// P1 attacks on turn 2.
    const POD: Scenario = Scenario::setup()
        .seats(3)
        .battlefield(P0, &[Card::EverWatchingThreshold])
        .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
        .library(P0, &[Card::Island; 3])
        .library(P1, &[Card::Island; 2]);

    pub const SCENARIOS: &[Scenario] = &[
        POD.titled("Attacking you and your planeswalker draws one card")
            .battlefield(P0, &[Card::EverWatchingThreshold, Prop::Planeswalker])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                attacks(THEM, ME),
                THEM.attacks_with(Prop::Flier),
                THEM.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                stack(1),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Hand, 1),
            ]),
        POD.titled("Attacking only your planeswalker draws a card")
            .battlefield(P0, &[Card::EverWatchingThreshold, Prop::Planeswalker])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Flier),
                THEM.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                THEM.done_attacking(),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
            ]),
        POD.titled("Attacking another opponent draws nothing")
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                attacks(THEM, Player(P2)),
                THEM.done_attacking(),
                advance_to(2, TurnStep::PostcombatMain),
                Player(P2).life(18),
                ME.has_cards(Zone::Hand, 0),
            ]),
        // They attacked you, though nothing attacks you any more.
        POD.titled("The card is drawn though the attacker has left the battlefield")
            .battlefield(
                P0,
                &[
                    Card::EverWatchingThreshold,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Prop::Removal])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.passes(),
                THEM.attacks_with(Prop::Flier),
                attacks(THEM, ME),
                THEM.done_attacking(),
                ME.casts(Prop::Removal),
                ME.targets(Prop::Flier),
                // The spell resolves first, and then the trigger.
                Resolve,
                stack(0),
                THEM.controls(Prop::Flier, 0),
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];
}
