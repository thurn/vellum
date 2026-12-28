// Generated from the card store by `just card header`: notes go below the end marker.
//! Fast Forward {4}{R}
//! Sorcery
//!
//! This spell costs {1} less to cast for each opponent you attacked this turn.
//! Goad all creatures your opponents control. (Until your next turn, those creatures attack each
//! combat if able and attack a player other than you if able.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FastForward
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&Amount::Tally(
            Players::You,
            Tally::OpponentsAttacked,
            Span::ThisTurn,
        )))
        .on_the_stack(),
        Ability::spell().effect(&goad(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FAST_FORWARD: &str = Card::FastForward;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // A goaded creature of the caster's would have to attack in the caster's own turn.
        Scenario::new("Only the opponent's creature is goaded and must attack")
            .battlefield(
                P0,
                &[
                    BEARS,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[BEARS])
            .hand(P0, &[FAST_FORWARD])
            .actions(&[
                ME.casts(FAST_FORWARD),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                // A goaded creature could not be held back.
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(18),
            ]),
    ];
}
