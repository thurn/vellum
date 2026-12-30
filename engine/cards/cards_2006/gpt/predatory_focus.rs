// Generated from the card store by `just card header`: notes go below the end marker.
//! Predatory Focus {3}{G}{G}
//! Sorcery
//!
//! You may have creatures you control assign their combat damage this turn as though they weren't
//! blocked.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creatures you control assign their combat damage this turn as though they weren't blocked."
static AS_THOUGH_UNBLOCKED: RuleChange = assigns_combat_damage(
    permanents(creature_you_control()),
    Assigns::AlwaysAsThoughUnblocked,
);

pub static CARD: CardDef = Printed::PredatoryFocus
    .abilities(&[Ability::spell().effect(&may(
        you(),
        &change_rule(&AS_THOUGH_UNBLOCKED, Duration::EndOfTurn),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FOCUS: &str = Card::PredatoryFocus;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a blocked creature deals its damage to the player after Predatory Focus")
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[FOCUS])
            .actions(&[
                ME.casts(FOCUS),
                Resolve,
                ME.answers(DecisionKind::YesNo, Pick::Yes),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
        Scenario::new("Predatory Focus covers a creature that comes under your control later")
            .interaction(&[Card::MonasterySwiftspear])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[FOCUS, Card::MonasterySwiftspear])
            .actions(&[
                ME.casts(FOCUS),
                Resolve,
                ME.answers(DecisionKind::YesNo, Pick::Yes),
                ME.casts(Card::MonasterySwiftspear),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::MonasterySwiftspear),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(19),
            ]),
        Scenario::new("a blocked creature stays blocked after Predatory Focus is declined")
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[FOCUS])
            .actions(&[
                ME.casts(FOCUS),
                Resolve,
                ME.no(),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
    ];
}
