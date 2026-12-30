// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulblast {3}{R}{R}{R}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice all creatures you control.
//! Soulblast deals damage to any target equal to the total power of the sacrificed creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Soulblast
    .additional_cost(&[CostPart::sacrifice_all(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Paid(PaidAmount::TotalPowerPaid),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Every creature of the caster's goes, and their powers are added: 2 and 2.
        Scenario::new("Soulblast sacrifices every creature and deals their total power")
            .hand(P0, &[Card::Soulblast])
            .battlefield(
                P0,
                &[
                    Card::GrizzlyBears,
                    Card::GrizzlyBears,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Card::GrizzlyBears])
            .actions(&[
                ME.casts(Card::Soulblast),
                ME.targets_player(THEM),
                ME.has(Zone::Graveyard, Card::GrizzlyBears, 2),
                Resolve,
                THEM.life(16),
                THEM.controls(Card::GrizzlyBears, 1),
            ]),
        // With no creature the additional cost is paid, and no damage is dealt.
        Scenario::new("Soulblast can be cast with no creature to sacrifice")
            .hand(P0, &[Card::Soulblast])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.casts(Card::Soulblast),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(20),
                ME.has(Zone::Graveyard, Card::Soulblast, 1),
            ]),
        // Two Soldier tokens made together may be kept as one stack, and each still counts.
        Scenario::new("Soulblast counts every token it sacrifices")
            .interaction(&[Card::RaiseTheAlarm])
            .hand(P0, &[Card::RaiseTheAlarm, Card::Soulblast])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.casts(Card::RaiseTheAlarm),
                Resolve,
                ME.casts(Card::Soulblast),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
            ]),
    ];
}
