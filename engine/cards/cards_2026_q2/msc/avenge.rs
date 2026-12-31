// Generated from the card store by `just card header`: notes go below the end marker.
//! Avenge {4}{W}{W}
//! Sorcery
//!
//! This spell costs {2} less to cast if a player attacked you during their last turn.
//! Destroy all creatures. You gain 1 life for each creature destroyed this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Avenge
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::AttackedYouLastTurn(Players::EachPlayer)),
        Ability::spell().effect(&sequence(&[
            destroy(permanents(Filter::Types(Types::CREATURE))),
            Effect::GainLife {
                player: you(),
                amount: Amount::DestroyedThisWay,
            },
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AVENGE: &str = Card::Avenge;

    /// P1 attacks P0 and leaves the game in that turn. P0's next turn comes before P1's
    /// would have, and the one after it comes after.
    const BASE: Scenario = Scenario::setup()
        .seats(3)
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[AVENGE])
        .battlefield(P0, &["Plains", "Plains", "Plains", "Plains"])
        .battlefield(P1, &[Prop::Vanilla])
        .battlefield(P2, &["Wall of Wood", "Wall of Wood"])
        .library(P0, &["Plains"; 4])
        .library(P2, &["Plains"; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("an attacker who left still counts until their next turn would have begun")
            .actions(&[
                Player(P1).attacks_with(Prop::Vanilla),
                Player(P1).answers(DecisionKind::AttackTarget, Pick::Player { player: P0 }),
                advance_to(2, TurnStep::PostcombatMain),
                Action::Concede { player: P1 },
                advance_to(4, TurnStep::PrecombatMain),
                ME.casts(AVENGE),
                Resolve,
                ME.life(20),
            ]),
        BASE.titled("once that turn would have begun the attacker no longer counts")
            .actions(&[
                Player(P1).attacks_with(Prop::Vanilla),
                Player(P1).answers(DecisionKind::AttackTarget, Pick::Player { player: P0 }),
                advance_to(2, TurnStep::PostcombatMain),
                Action::Concede { player: P1 },
                advance_to(6, TurnStep::PrecombatMain),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: AVENGE,
                    available: false,
                }),
            ]),
    ];
}
