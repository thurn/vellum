// Generated from the card store by `just card header`: notes go below the end marker.
//! Signature Slam {2}{G}
//! Instant
//!
//! Put a +1/+1 counter on target creature you control, then each modified creature you control
//! deals damage equal to its power to target creature you don't control. (Equipment, Auras you
//! control, and counters are modifications.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each modified creature you control".
const MODIFIED: Objects = permanents(Filter::All(&[creature(), Filter::Modified, yours()]));

pub static CARD: CardDef = Printed::SignatureSlam
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[creature(), Filter::Not(&yours())])),
        ])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            Effect::Damage(DamageInstruction::DealDamageFrom {
                from: MODIFIED,
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(MODIFIED),
            }),
        ]))])
    .card();
