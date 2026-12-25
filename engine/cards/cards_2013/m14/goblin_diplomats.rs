// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Diplomats {1}{R}
//! Creature — Goblin, 2/1
//!
//! {T}: Each creature attacks this turn if able.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinDiplomats
    .abilities(&[Ability::activated(Cost::TAP).effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::MustAttack(permanents(Filter::Types(Types::CREATURE))),
            when: When::AsUsual,
        },
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DIPLOMATS: &str = Card::GoblinDiplomats;
    const HASTY: &str = Card::RagingGoblin;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a creature that enters after the ability resolves must attack")
            .interaction(&[HASTY])
            .hand(P0, &[HASTY])
            .battlefield(P0, &[DIPLOMATS, Card::Mountain])
            .actions(&[
                ME.activates(DIPLOMATS, 0),
                Resolve,
                ME.casts(HASTY),
                Resolve,
                // The one attacker and the one player to attack are the only answers.
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(19),
            ]),
        Scenario::new("a tapped creature and one that came this turn don't have to attack")
            .battlefield(P0, &[DIPLOMATS])
            .permanents(
                P0,
                &[
                    Permanent::new(Prop::GreenCreature).tapped(),
                    Permanent::new(Prop::Vanilla).sick(),
                ],
            )
            .actions(&[
                ME.activates(DIPLOMATS, 0),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                ME.tapped(Prop::Vanilla, 0),
            ]),
        Scenario::new("the controller of a creature that must attack chooses what it attacks")
            .battlefield(P0, &[DIPLOMATS, Prop::Vanilla])
            .battlefield(P1, &[Prop::Planeswalker])
            .actions(&[
                ME.activates(DIPLOMATS, 0),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                // The one attacker is the only answer.
                ME.deciding(DecisionKind::AttackTarget, 2),
                ME.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
    ];
}
