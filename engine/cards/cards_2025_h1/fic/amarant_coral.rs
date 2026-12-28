// Generated from the card store by `just card header`: notes go below the end marker.
//! Amarant Coral {2}{R}{G}
//! Legendary Creature — Human Monk, 5/4
//!
//! Trample
//! Amarant Coral attacks each combat if able.
//! No Mercy — Whenever Amarant Coral deals combat damage to an opponent, it deals that much damage
//! to each other opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each other opponent": every one but the opponent dealt combat damage.
const EACH_OTHER_OPPONENT: Players = Players::Who(
    &Players::EachOpponent,
    &Condition::Not(&Condition::IsPlayer(Players::You, Players::ThatPlayer)),
);

pub static CARD: CardDef = Printed::AmarantCoral
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.whose(Players::EachOpponent))
            .effect(&Effect::DealDamage {
                to: Recipients::Players(EACH_OTHER_OPPONENT),
                amount: Amount::Carried,
            }),
    ])
    .flavor_words(&[FlavorWord::new(1, "No Mercy")])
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

    const AMARANT: &str = Card::AmarantCoral;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The opponent who was not dealt the damage is dealt as much, once")
                .seats(3)
                .battlefield(P0, &[AMARANT])
                .actions(&[
                    at(ME, THEM),
                    advance_to(1, TurnStep::PostcombatMain),
                    ME.life(20),
                    THEM.life(15),
                    Player(P2).life(15),
                ]),
        ];
}
