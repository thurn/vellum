// Generated from the card store by `just card header`: notes go below the end marker.
//! Judgment Bolt {3}{R}
//! Instant
//!
//! Judgment Bolt deals 5 damage to target creature and X damage to that creature's controller,
//! where X is the number of Equipment you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_EQUIPMENT: Objects =
    permanents(Filter::All(&[Filter::Subtype(Subtype::Equipment), yours()]));

pub static CARD: CardDef = Printed::JudgmentBolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::Permanents(target()), Amount::Fixed(5)),
                (
                    Recipients::Players(controller_of(target())),
                    Amount::Count(&YOUR_EQUIPMENT),
                ),
            ],
        }))])
    .card();
