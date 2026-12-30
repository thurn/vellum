// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline Tyrant {2}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! You don't lose unspent red mana as steps and phases end.
//! When this creature dies, you may pay any amount of {R}. When you do, it deals that much damage
//! to any target.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::LeylineTyrant
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::keeps_unspent_mana(ManaColor::Red)),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may_pay_any_times(you(), mana("{R}")),
            reflexive_carrying(Condition::Did, 2, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Carried,
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TYRANT: &str = Card::LeylineTyrant;
    const LANDS: &[&str] = &[
        TYRANT,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a dying Leyline Tyrant deals no damage when you decline to pay")
            .interaction(&[Card::Murder])
            .battlefield(P0, LANDS)
            .hand(P0, &[Card::Murder])
            .actions(&[ME.casts(Card::Murder), ME.no(), THEM.life(20)]),
        Scenario::new("a dying Leyline Tyrant deals damage equal to the red mana paid")
            .interaction(&[Card::Murder])
            // Only the opponent pays for Murder, so three red mana are all the Tyrant's controller has.
            .battlefield(
                P0,
                &[TYRANT, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P1, &[Card::Murder])
            .at(1, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(Card::Murder),
                ME.yes(),
                ME.yes(),
                ME.yes(),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
    ];
}
