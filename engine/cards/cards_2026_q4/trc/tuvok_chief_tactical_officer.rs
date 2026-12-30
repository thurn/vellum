// Generated from the card store by `just card header`: notes go below the end marker.
//! Tuvok, Chief Tactical Officer {2}{U}
//! Legendary Creature — Vulcan Officer, 2/3
//!
//! Flash
//! When Tuvok enters during the declare attackers step, choose up to two target attacking
//! creatures. For each of them, you may reselect which player or permanent that creature is
//! attacking. (A creature can't attack its controller.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TuvokChiefTacticalOfficer
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .triggers_while(&during(None, TurnPoint::Step(TurnStep::DeclareAttackers)))
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Attacking]),
            )
            .range(0, 2),
        )
        .effect(&Effect::Keyword(&KeywordEffect::Combat(
            CombatEffect::ReselectAttackTarget {
                attackers: target(),
                optional: true,
            },
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Tuvok turns an attack on a player to their planeswalker")
                .at(2, P1, TurnStep::BeginningOfCombat)
                .hand(P0, &[Card::TuvokChiefTacticalOfficer])
                .battlefield(
                    P0,
                    &[Card::Island, Card::Island, Card::Island, Prop::Planeswalker],
                )
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.passes(),
                    THEM.attacks_with(Prop::Vanilla),
                    THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                    ME.casts(Card::TuvokChiefTacticalOfficer),
                    Resolve,
                    ME.target_count(1),
                    Resolve,
                    ME.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                    // Tuvok could block, and stays out of it.
                    ME.answers(DecisionKind::Blocker, Pick::Done),
                    advance_to(2, TurnStep::PostcombatMain),
                    ME.life(20),
                    ME.has_loyalty(Prop::Planeswalker, 1),
                ]),
        ];
}
