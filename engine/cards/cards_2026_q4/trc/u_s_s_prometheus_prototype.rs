// Generated from the card store by `just card header`: notes go below the end marker.
//! U.S.S. Prometheus, Prototype {5}
//! Legendary Artifact — Spacecraft, 6/6
//!
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 4+.)
//! 4+ | Flying
//! 8+ | Multivector Assault Mode — Whenever U.S.S. Prometheus deals combat damage to an opponent,
//! it deals that much damage to each other opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The opponents other than the one dealt combat damage.
const OTHER_OPPONENTS: Players = Players::Who(
    &Players::EachOther(&Players::You),
    &Condition::Not(&Condition::IsPlayer(Players::You, Players::ThatPlayer)),
);

pub static CARD: CardDef = Printed::USSPrometheusPrototype
    .abilities(&[
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<4>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[Modification::grant(0)])),
    ])
    .grants(&[Ability::triggered(
        &Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.whose(Players::EachOpponent),
    )
    .effect(&Effect::DealDamage {
        to: Recipients::Players(OTHER_OPPONENTS),
        amount: Amount::Carried,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHIP: &str = Card::USSPrometheusPrototype;
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Only the opponent who was not dealt combat damage is dealt it again")
                .seats(3)
                .permanents(P0, &[Permanent::new(SHIP).counters(CounterKind::Charge, 8)])
                .actions(&[
                    ME.attacks_with(SHIP),
                    ME.answers(
                        DecisionKind::AttackTarget,
                        Pick::Player {
                            player: THEM.seat(),
                        },
                    ),
                    advance_to(1, TurnStep::PostcombatMain),
                    ME.life(20),
                    THEM.life(14),
                    Player(P2).life(14),
                ]),
        ];
}
