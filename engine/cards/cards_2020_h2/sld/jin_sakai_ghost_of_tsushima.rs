// Generated from the card store by `just card header`: notes go below the end marker.
//! Jin Sakai, Ghost of Tsushima {1}{W}{U}{B}
//! Legendary Creature — Human Samurai, 2/4
//!
//! Whenever Jin Sakai deals combat damage to a player, draw a card.
//! Whenever a creature you control attacks a player, if no other creatures are attacking that
//! player, choose one —
//! • Standoff — It gains double strike until end of turn.
//! • Ghost — It can't be blocked this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const YOURS_ATTACKS_A_PLAYER: Trigger =
    Trigger::of(TriggerEvent::Attacks, Subject::A(creature_you_control()))
        .attacking(Players::EachOpponent);

const STANDOFF: Effect = modify(
    Objects::TriggeredOn,
    &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    Duration::EndOfTurn,
);

const GHOST: Effect = change_rule(
    &RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::TriggeredOn),
        when: When::AsUsual,
    },
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::JinSakaiGhostOfTsushima
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
        Ability::triggered(&YOURS_ATTACKS_A_PLAYER)
            .only_if(&Condition::AttackingThatPlayerAlone(Objects::TriggeredOn))
            .choosing(&Modal::choose_one(&[
                Mode::new(&STANDOFF, &[]).costed(ManaCost::NONE, Some("Standoff")),
                Mode::new(&GHOST, &[]).costed(ManaCost::NONE, Some("Ghost")),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JIN: &str = Card::JinSakaiGhostOfTsushima;
    const ISLAND: &str = Card::Island;
    const STANDOFF: Action = ME.answers(DecisionKind::Mode, Pick::Number { n: 0 });
    const GHOST: Action = ME.answers(DecisionKind::Mode, Pick::Number { n: 1 });

    const fn at(player: Player) -> Action {
        ME.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: player.seat(),
            },
        )
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Jin Sakai attacks a player alone, strikes twice and draws twice")
            .battlefield(P0, &[JIN])
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .actions(&[
                ME.attacks_with(JIN),
                STANDOFF,
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
                ME.has(Zone::Hand, ISLAND, 2),
            ]),
        Scenario::new("Another creature of yours that attacks alone can't be blocked")
            .battlefield(P0, &[JIN, Prop::GreenWhiteCreature])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.attacks_with(Prop::GreenWhiteCreature),
                ME.done_attacking(),
                GHOST,
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("Two creatures that attack one player trigger nothing")
            .battlefield(P0, &[JIN, Prop::GreenWhiteCreature])
            .actions(&[
                ME.attacks_with(JIN),
                ME.attacks_with(Prop::GreenWhiteCreature),
                stack(0),
                THEM.life(15),
            ]),
        Scenario::new("A creature that attacks that player's planeswalker does not count")
            .battlefield(P0, &[JIN, Prop::GreenWhiteCreature])
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .battlefield(P1, &[Prop::Planeswalker])
            .actions(&[
                ME.attacks_with(JIN),
                ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                ME.attacks_with(Prop::GreenWhiteCreature),
                ME.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                // Only Jin Sakai attacks a player.
                STANDOFF,
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
            ]),
        Scenario::new("Three creatures that attack three players trigger three times")
            .seats(4)
            .battlefield(P0, &[JIN, Prop::GreenWhiteCreature, Prop::GreenCreature])
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .actions(&[
                ME.attacks_with(JIN),
                at(THEM),
                ME.attacks_with(Prop::GreenWhiteCreature),
                at(Player(P2)),
                ME.attacks_with(Prop::GreenCreature),
                at(Player(P3)),
                ME.chooses(DecisionKind::TriggerOrder, JIN),
                GHOST,
                ME.chooses(DecisionKind::TriggerOrder, JIN),
                GHOST,
                STANDOFF,
                advance_to(2, TurnStep::PrecombatMain),
                Player(P1).life(18),
                Player(P2).life(17),
                Player(P3).life(16),
            ]),
        Scenario::new("Two that attack one player don't keep a third from triggering on another")
            .seats(4)
            .battlefield(P0, &[JIN, Prop::GreenWhiteCreature, Prop::GreenCreature])
            .actions(&[
                ME.attacks_with(JIN),
                at(THEM),
                ME.attacks_with(Prop::GreenWhiteCreature),
                at(Player(P2)),
                ME.attacks_with(Prop::GreenCreature),
                at(Player(P2)),
                STANDOFF,
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                Player(P1).life(16),
                Player(P2).life(15),
            ]),
    ];
}
