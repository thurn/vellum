// Generated from the card store by `just card header`: notes go below the end marker.
//! Origin of Metalbending {1}{G}
//! Instant — Lesson
//!
//! Choose one —
//! • Destroy target artifact or enchantment.
//! • Put a +1/+1 counter on target creature you control. It gains indestructible until end of turn.
//! (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OriginOfMetalbending
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::Types(
                    Types::ARTIFACT.union(Types::ENCHANTMENT),
                ))],
            ),
            Mode::new(
                &sequence(&[
                    add_counters(target(), CounterKind::PlusOne, 1),
                    modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                        Duration::EndOfTurn,
                    ),
                ]),
                &[TargetSpec::permanent(creature_you_control())],
            ),
        ],
        spree: false,
    })])
    .card();
