// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Fire {R}
//! Instant
//!
//! Kicker {4} (You may pay an additional {4} as you cast this spell.)
//! Shivan Fire deals 2 damage to target creature. If this spell was kicked, it deals 4 damage
//! instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivanFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
