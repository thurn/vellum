// Generated from the card store by `just card header`: notes go below the end marker.
//! Sontaran General {4}{R}
//! Creature — Alien Soldier, 5/5
//!
//! Trample, haste
//! Battalion — Whenever this creature and at least two other creatures attack, for each opponent,
//! goad up to one target creature that player controls. Those creatures can't block this turn.
//! (Until your next turn, they attack each combat if able and attack a player other than you if
//! able.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SontaranGeneral
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
        .target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .for_each_opponent(),
        )
        .effect(&sequence(&[
            goad(target()),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GENERAL: &str = Card::SontaranGeneral;
    const AT_P1: Action = ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 });

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sontaran General goads one creature of each of two opponents")
                .seats(3)
                .interaction(&[Card::HillGiant, Card::CrawWurm])
                .battlefield(P0, &[GENERAL, Card::GrizzlyBears, Card::GrizzlyBears])
                .battlefield(P1, &[Card::HillGiant])
                .battlefield(P2, &[Card::CrawWurm])
                .actions(&[
                    ME.attacks_with(GENERAL),
                    AT_P1,
                    ME.attacks_with(Card::GrizzlyBears),
                    AT_P1,
                    ME.attacks_with(Card::GrizzlyBears),
                    AT_P1,
                    ME.target_count(2),
                    ME.targets(Card::HillGiant),
                    Resolve,
                    stack(0),
                    // Neither goaded creature can block, so every attacker connects.
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(11),
                ]),
        ];
}
