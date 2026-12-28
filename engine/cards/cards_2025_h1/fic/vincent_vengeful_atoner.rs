// Generated from the card store by `just card header`: notes go below the end marker.
//! Vincent, Vengeful Atoner {2}{R}
//! Legendary Creature — Assassin, 3/3
//!
//! Menace
//! Whenever one or more creatures you control deal combat damage to a player, put a +1/+1 counter
//! on Vincent.
//! Chaos — Whenever Vincent deals combat damage to an opponent, it deals that much damage to each
//! other opponent if Vincent's power is 7 or greater.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each other opponent": every one but the opponent dealt combat damage.
const EACH_OTHER_OPPONENT: Players = Players::Who(
    &Players::EachOpponent,
    &Condition::Not(&Condition::IsPlayer(Players::You, Players::ThatPlayer)),
);

const YOURS_DAMAGE_A_PLAYER: Trigger =
    Trigger::combat_damage_batch(creature_you_control(), Players::EachPlayer);

pub static CARD: CardDef = Printed::VincentVengefulAtoner
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&YOURS_DAMAGE_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        // His power is read as the ability resolves, not as the damage is dealt.
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.whose(Players::EachOpponent))
            .effect(&if_then(
                Condition::Compare(
                    Amount::Power(Objects::This),
                    Comparison::AtLeast,
                    Amount::Fixed(7),
                ),
                &Effect::DealDamage {
                    to: Recipients::Players(EACH_OTHER_OPPONENT),
                    amount: Amount::Carried,
                },
            )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Chaos")])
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

    const VINCENT: &str = Card::VincentVengefulAtoner;

    pub const SCENARIOS: &[Scenario] = &[
        // He had 6 power as he dealt the damage, and the counter resolves before his last ability.
        Scenario::new("Vincent's power is read as his last ability resolves")
            .seats(3)
            .permanents(
                P0,
                &[Permanent::new(VINCENT).counters(CounterKind::PlusOne, 3)],
            )
            .actions(&[
                ME.attacks_with(VINCENT),
                at(ME, THEM),
                ME.chooses(DecisionKind::TriggerOrder, VINCENT),
                stack(2),
                Resolve,
                Resolve,
                ME.pt(VINCENT, 7, 7),
                THEM.life(14),
                Player(P2).life(14),
            ]),
        Scenario::new("Below 7 power Vincent deals no more damage")
            .seats(3)
            .permanents(
                P0,
                &[Permanent::new(VINCENT).counters(CounterKind::PlusOne, 2)],
            )
            .actions(&[
                ME.attacks_with(VINCENT),
                at(ME, THEM),
                ME.chooses(DecisionKind::TriggerOrder, VINCENT),
                stack(2),
                Resolve,
                Resolve,
                ME.pt(VINCENT, 6, 6),
                THEM.life(15),
                Player(P2).life(20),
            ]),
    ];
}
