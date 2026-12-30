// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian Archon {4}{W}{W}
//! Creature — Archon, 5/5
//!
//! Flying
//! As this creature enters, secretly choose an opponent.
//! Reveal the player you chose: You and target permanent you control each gain protection from the
//! chosen player until end of turn. Activate only once.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardianArchon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::CHOOSE_OPPONENT_SECRETLY),
        Ability::activated(Cost::of_parts(&[CostPart::REVEAL_CHOSEN_OPPONENT]))
            .target(&TargetSpec::permanent(Filter::Whose(&Players::You)))
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::PlayerProtection(Protection::CHOSEN_PLAYER),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
                modify(
                    target(),
                    &[Modification::AddProtection(Protection::CHOSEN_PLAYER)],
                    Duration::EndOfTurn,
                ),
            ]))
            .activate_only_once(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "you and your creature are protected from the opponent you secretly chose",
    )
    .seats(3)
    .hand(P0, &[Card::GuardianArchon])
    .battlefield(
        P0,
        &[
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::GrizzlyBears,
        ],
    )
    .battlefield(P2, &[Prop::Vanilla])
    .actions(&[
        ME.casts(Card::GuardianArchon),
        Resolve,
        ME.chooses_player(Player(P2)),
        ME.passes(),
        ME.passes(),
        ME.answers(DecisionKind::Attacker, Pick::Done),
        advance_to(3, TurnStep::BeginningOfCombat),
        Player(P2).passes(),
        ME.passes(),
        Player(P2).attacks_with(Prop::Vanilla),
        Player(P2).answers(DecisionKind::AttackTarget, Pick::Player { player: P0 }),
        ME.activates(Card::GuardianArchon, 1),
        ME.targets(Card::GrizzlyBears),
        ME.answers(DecisionKind::Blocker, Pick::Done),
        advance_to(3, TurnStep::PostcombatMain),
        ME.life(20),
    ])];
}
