// Generated from the card store by `just card header`: notes go below the end marker.
//! Talon of Pain {4}
//! Artifact
//!
//! Whenever a source you control other than this artifact deals damage to an opponent, put a charge
//! counter on this artifact.
//! {X}, {T}, Remove X charge counters from this artifact: It deals X damage to any target.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, SpecIx, Subject};

pub static CARD: CardDef = Printed::TalonOfPain
    .abilities(&[
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::Another(Filter::Whose(&Players::You)),
                Dealing::Any,
                DealtTo::Player,
            )
            .whose(Players::EachOpponent),
        )
        .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of(
            mana("{X}"),
            &[CostPart::TAP, CostPart::remove_x(CounterKind::Charge)],
        ))
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TALON: &str = Card::TalonOfPain;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("your spell's damage adds a counter and the Talon's own does not")
                .interaction(&[BOLT])
                .battlefield(P0, &[TALON, Card::Mountain, Card::Mountain])
                .hand(P0, &[BOLT])
                .actions(&[
                    ME.casts(BOLT),
                    ME.targets_player(THEM),
                    Resolve,
                    Resolve,
                    ME.counters(TALON, CounterKind::Charge, 1),
                    ME.activates(TALON, 1),
                    ME.x(1),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(16),
                    ME.counters(TALON, CounterKind::Charge, 0),
                ]),
        ];
}
