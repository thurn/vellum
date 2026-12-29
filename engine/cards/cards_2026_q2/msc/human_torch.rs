// Generated from the card store by `just card header`: notes go below the end marker.
//! Human Torch {3}{R}
//! Legendary Creature — Human Hero, 3/2
//!
//! At the beginning of combat on your turn, if you've cast a noncreature spell this turn, Human
//! Torch gains flying, double strike, and haste until end of turn.
//! Whenever Human Torch attacks, you may pay {R}{G}{W}{U}. If you do, until end of turn, whenever
//! he deals combat damage to an opponent, he deals that much damage to each other opponent.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

/// "Each other opponent": every one but the opponent dealt combat damage.
const EACH_OTHER_OPPONENT: Players = Players::Who(
    &Players::EachOpponent,
    &Condition::Not(&Condition::IsPlayer(Players::You, Players::ThatPlayer)),
);

pub static CARD: CardDef = Printed::HumanTorch
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::CastSpellThisTurn(
                Players::You,
                &Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&modify(
                this(),
                &[Modification::AddKeywords(
                    Keywords::FLYING
                        .union(Keywords::DOUBLE_STRIKE)
                        .union(Keywords::HASTE),
                )],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            may_pay(you(), mana("{R}{G}{W}{U}")),
            if_then(Condition::Did, &delay_with(2, this())),
        ])),
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    Subject::Carried(Filter::Any),
                    Dealing::Combat,
                    DealtTo::Player,
                )
                .whose(Players::EachOpponent)
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&Effect::DealDamage {
            to: Recipients::Players(EACH_OTHER_OPPONENT),
            amount: Amount::Carried,
        }),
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

    const TORCH: &str = Card::HumanTorch;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Paying on attack deals combat damage once to defender and once to each other opponent",
    )
    .seats(3)
    .battlefield(
        P0,
        &[
            TORCH,
            Card::Mountain,
            Card::Forest,
            Card::Plains,
            Card::Island,
        ],
    )
    .actions(&[
        ME.attacks_with(TORCH),
        at(ME, THEM),
        Resolve,
        ME.yes(),
        advance_to(1, TurnStep::PostcombatMain),
        ME.life(20),
        THEM.life(17),
        Player(P2).life(17),
    ])];
}
