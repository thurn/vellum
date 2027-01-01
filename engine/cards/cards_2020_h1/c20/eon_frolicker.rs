// Generated from the card store by `just card header`: notes go below the end marker.
//! Eon Frolicker {2}{U}{U}
//! Creature — Elemental Otter, 5/5
//!
//! Flying
//! When this creature enters, if you cast it, target opponent takes an extra turn after this one.
//! Until your next turn, you and planeswalkers you control gain protection from that player. (You
//! and planeswalkers you control can't be targeted, dealt damage, or enchanted by anything
//! controlled by that player.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EonFrolicker
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        Effect::Turn(TurnEffect::ExtraTurn(target_player(), None)),
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::PlayerProtection(Protection::TARGET_PLAYER),
                when: When::AsUsual,
            },
            Duration::UntilYourNextTurn,
        ),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddProtection(Protection::TARGET_PLAYER)],
            Duration::UntilYourNextTurn,
        ),
    ]))
    .target(&TargetSpec::opponent())
    .only_if(&Condition::Cast(Objects::This))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OTTER: &str = Card::EonFrolicker;

    pub const SCENARIOS: &[Scenario] = &[
        // The player on the left of the targeted opponent attacks as usual.
        Scenario::new("only the targeted opponent's creatures deal no damage, on their extra turn")
            .seats(4)
            .hand(P0, &[OTTER])
            .battlefield(P0, &[Card::Island; 4])
            .battlefield(P2, &[Prop::Vanilla])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(OTTER),
                Resolve,
                ME.targets_player(Player(P2)),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                Player(P2).passes(),
                Player(P2).attacks_with(Prop::Vanilla),
                Player(P2).answers(DecisionKind::AttackTarget, Pick::Player { player: P0 }),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                advance_to(3, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::GreenCreature),
                THEM.answers(DecisionKind::AttackTarget, Pick::Player { player: P0 }),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(3, TurnStep::PostcombatMain),
                ME.life(18),
            ]),
    ];
}
