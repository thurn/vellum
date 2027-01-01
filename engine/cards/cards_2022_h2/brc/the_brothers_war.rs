// Generated from the card store by `just card header`: notes go below the end marker.
//! The Brothers' War {3}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create two tapped Powerstone tokens.
//! II — Choose two target players. Until your next turn, each creature they control attacks the
//! other chosen player each combat if able.
//! III — This Saga deals X damage to any target and X damage to any other target, where X is the
//! number of artifacts you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;
use vellum_card::SpecIx;

/// "Each creature they control attacks the other chosen player each combat if able."
static ATTACK_EACH_OTHER: RuleChange = RuleChange {
    players: target_player(),
    what: Governed::AttackEachOther,
    when: When::AsUsual,
};

/// "The number of artifacts you control."
const ARTIFACTS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    yours(),
])));

pub static CARD: CardDef = Printed::TheBrothersWar
    .abilities(&[
        Ability::chapter(1).effect(&create_tapped_tokens(you(), &POWERSTONE, 2)),
        Ability::chapter(2)
            .target(&TargetSpec::exactly(2, TargetKind::Player, Filter::Any))
            .effect(&change_rule(
                &ATTACK_EACH_OTHER,
                Duration::UntilYourNextTurn,
            )),
        Ability::chapter(3)
            .targeting(&[
                TargetSpec::any_target(),
                TargetSpec::any_target().distinct(),
            ])
            .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[
                    (Recipients::target(SpecIx::new(0)), ARTIFACTS),
                    (Recipients::target(SpecIx::new(1)), ARTIFACTS),
                ],
            })),
    ])
    .card()
    .creating(&[&POWERSTONE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WAR: &str = Card::TheBrothersWar;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Chapter III deals damage equal to your artifacts to a creature and a player",
    )
    .at(3, P0, TurnStep::Upkeep)
    .permanents(
        P0,
        &[
            Permanent::new(WAR).counters(CounterKind::Lore, 2),
            Permanent::new(Prop::Artifact),
            Permanent::new(Prop::Equipment),
        ],
    )
    .battlefield(P1, &[Prop::GreenCreature, Prop::Artifact])
    .library(P0, &[Card::Mountain; 2])
    .library(P1, &[Card::Mountain; 2])
    .actions(&[
        advance_to(3, TurnStep::Draw),
        ME.passes(),
        ME.targets(Prop::GreenCreature),
        ME.targets_player(THEM),
        Resolve,
        // P1's own artifact is not counted.
        THEM.life(18),
        THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
        ME.has(Zone::Graveyard, WAR, 1),
    ])];
}
