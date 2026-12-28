// Generated from the card store by `just card header`: notes go below the end marker.
//! Seifer, Balamb Rival {2}{B}{R}
//! Legendary Creature — Human Mercenary, 4/3
//!
//! First strike
//! Whenever you attack a player, goad target creature that player controls.
//! Whenever a creature attacking one of your opponents becomes blocked by two or more creatures,
//! that attacking creature gains deathtouch until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Subject;

const YOU_ATTACK_A_PLAYER: Trigger =
    Trigger::attack_with(Players::You, Filter::Any, Declared::ANY.at_player());

/// Any player's creature, but never one that attacks a planeswalker or a battle.
const ATTACKING_AN_OPPONENT: Filter =
    Filter::All(&[creature(), Filter::AttackingPlayer(&Players::EachOpponent)]);

pub static CARD: CardDef = Printed::SeiferBalambRival
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&YOU_ATTACK_A_PLAYER)
            .target(&TargetSpec::creature().that_player_controls())
            .effect(&goad(target())),
        Ability::triggered(
            &const { Trigger::becomes_blocked_by_at_least(Subject::A(ATTACKING_AN_OPPONENT), 2) },
        )
        .effect(&modify(
            that_card(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn at(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    const SEIFER: &str = Card::SeiferBalambRival;

    pub const SCENARIOS: &[Scenario] = &[
        // Two creatures attack P1 and one attacks P2: one ability about each player.
        Scenario::new("Each attacked player has one creature goaded")
            .seats(3)
            .battlefield(
                P0,
                &[
                    SEIFER,
                    Prop::Vanilla,
                    Prop::GreenCreature,
                    Prop::GreenWhiteCreature,
                ],
            )
            .battlefield(P1, &[Prop::ColorlessCreature, Prop::Vanilla])
            .battlefield(P2, &[Prop::GreenCreature])
            .actions(&[
                ME.attacks_with(Prop::Vanilla),
                at(ME, THEM),
                ME.attacks_with(Prop::GreenCreature),
                at(ME, THEM),
                ME.attacks_with(Prop::GreenWhiteCreature),
                at(ME, Player(P2)),
                ME.done_attacking(),
                // The one about P1 is asked for a target among P1's two creatures alone.
                ME.chooses(DecisionKind::TriggerOrder, SEIFER),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(Prop::Vanilla),
                stack(2),
                Resolve,
                Resolve,
            ]),
        // Three blockers in all, but two of them block one attacker.
        Scenario::new("Only the attacker with two blockers of its own gains deathtouch")
            .battlefield(P0, &[SEIFER, Prop::Vanilla, Prop::GreenWhiteCreature])
            .battlefield(
                P1,
                &[Prop::GreenCreature, Card::CrawWurm, Prop::ColorlessCreature],
            )
            .actions(&[
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(Prop::GreenWhiteCreature),
                ME.done_attacking(),
                ME.targets(Prop::ColorlessCreature),
                Resolve,
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::BlockTarget, Prop::GreenWhiteCreature),
                THEM.chooses(DecisionKind::Blocker, Card::CrawWurm),
                THEM.chooses(DecisionKind::BlockTarget, Prop::GreenWhiteCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::ColorlessCreature),
                THEM.chooses(DecisionKind::BlockTarget, Prop::Vanilla),
                stack(1),
                Resolve,
                ME.passes(),
                ME.chooses(DecisionKind::DamageDivision, Card::CrawWurm),
                ME.chooses(DecisionKind::DamageDivision, Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                // One damage to each of its blockers is enough.
                THEM.has(Zone::Graveyard, Card::CrawWurm, 1),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
    ];
}
