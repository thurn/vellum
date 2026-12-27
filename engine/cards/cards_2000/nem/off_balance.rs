// Generated from the card store by `just card header`: notes go below the end marker.
//! Off Balance {W}
//! Instant
//!
//! Target creature can't attack or block this turn.
// End of the generated card header.
// Provisional (unread db072fda725c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OffBalance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Attack(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// Each scenario leaves one creature that could attack or block, and Off Balance stops it.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the targeted creature can't attack")
            .battlefield(P0, &[Prop::GreenCreature, Card::Plains])
            .hand(P0, &[Card::OffBalance])
            .actions(&[
                ME.casts(Card::OffBalance),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        Scenario::new("the targeted creature can't block")
            .battlefield(P0, &[Prop::GreenCreature, Card::Plains])
            .hand(P0, &[Card::OffBalance])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::OffBalance),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
    ];
}
