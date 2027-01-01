// Generated from the card store by `just card header`: notes go below the end marker.
//! Combo Attack {2}{G}
//! Sorcery
//!
//! Two target creatures your team controls each deal damage equal to their power to target
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ComboAttack
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::exactly(
                2,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), your_teams()]),
            ),
            TargetSpec::creature(),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: target(),
            to: &Recipients::Permanents(nth_target(1)),
            amount: Amount::Power(target()),
        }))])
    .card();
