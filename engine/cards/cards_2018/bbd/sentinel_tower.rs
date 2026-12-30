// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentinel Tower {4}
//! Artifact
//!
//! Whenever an instant or sorcery spell is cast during your turn, this artifact deals damage to any
//! target equal to 1 plus the number of instant and sorcery spells cast before that spell this
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SentinelTower
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, instant_or_sorcery()))
            .triggers_while(&Condition::TurnOf(Players::You))
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Plus(1, &Amount::InstantsAndSorceriesCastBefore),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TOWER: &str = Card::SentinelTower;
    const BOLT: &str = Card::LightningBolt;
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Each instant or sorcery of either player deals one more than the last")
            .interaction(&[BOLT])
            .battlefield(P0, &[TOWER, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[Card::Mountain])
            .hand(P0, &[BOLT, BOLT, Prop::ColorlessCreature])
            .hand(P1, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                Resolve,
                ME.life(17),
                Resolve,
                THEM.life(14),
                // A creature spell doesn't count.
                ME.casts(Prop::ColorlessCreature),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.targets_player(THEM),
                THEM.life(8),
            ]),
        Scenario::new("A spell cast during another player's turn does nothing")
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[TOWER])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                stack(1),
                Resolve,
                ME.life(17),
                THEM.life(20),
            ]),
    ];
}
