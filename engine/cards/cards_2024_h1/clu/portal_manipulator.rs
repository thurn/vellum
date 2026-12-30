// Generated from the card store by `just card header`: notes go below the end marker.
//! Portal Manipulator {2}{W/U}{W/U}
//! Creature — Human Wizard, 3/2
//!
//! Flash
//! When this creature enters during the declare attackers step, choose target player and any number
//! of target attacking creatures their opponents control. Those creatures are now attacking that
//! player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Any number of target attacking creatures their opponents control": the player is the first
/// target.
const ATTACKERS: TargetSpec = TargetSpec::permanent(Filter::All(&[creature(), Filter::Attacking]))
    .range(0, u8::MAX)
    .controlled_by_opponent_of_target(0);

pub static CARD: CardDef = Printed::PortalManipulator
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .triggers_while(&during(None, TurnPoint::Step(TurnStep::DeclareAttackers)))
        .targeting(&[TargetSpec::player(), ATTACKERS])
        .effect(&Effect::Keyword(&KeywordEffect::Combat(
            CombatEffect::MoveAttackers {
                attackers: nth_target(1),
                player: target_player(),
            },
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PORTAL: &str = Card::PortalManipulator;
    const LANDS: [&str; 4] = [Card::Island, Card::Island, Card::Plains, Card::Plains];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("attackers are moved from you to the third player")
            .seats(3)
            .at(2, P1, TurnStep::BeginningOfCombat)
            .hand(P0, &[PORTAL])
            .battlefield(P0, &LANDS)
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .actions(&[
                ME.passes(),
                THEM.attacks_with(Prop::Vanilla),
                THEM.answers(DecisionKind::AttackTarget, Pick::Player { player: P0 }),
                THEM.attacks_with(Prop::Flier),
                THEM.answers(DecisionKind::AttackTarget, Pick::Player { player: P0 }),
                ME.casts(PORTAL),
                Resolve,
                ME.targets_player(Player(P2)),
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 2 }),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                Player(P2).life(15),
            ]),
        Scenario::new("an attacker of your planeswalker is moved to you")
            .at(2, P1, TurnStep::BeginningOfCombat)
            .hand(P0, &[PORTAL])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Plains,
                    Card::Plains,
                    Prop::Planeswalker,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.passes(),
                THEM.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                ME.casts(PORTAL),
                Resolve,
                ME.targets_player(Player(P0)),
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Resolve,
                THEM.passes(),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(18),
                ME.controls(Prop::Planeswalker, 1),
            ]),
        Scenario::new("choosing the attacking player leaves no creature of an opponent to target")
            .at(2, P1, TurnStep::BeginningOfCombat)
            .hand(P0, &[PORTAL])
            .battlefield(P0, &LANDS)
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.passes(),
                THEM.attacks_with(Prop::Vanilla),
                ME.casts(PORTAL),
                Resolve,
                ME.targets_player(Player(P1)),
                Resolve,
                THEM.passes(),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(18),
            ]),
    ];
}
