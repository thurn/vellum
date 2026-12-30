// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghitu Fire {X}{R}
//! Sorcery
//!
//! You may cast this spell as though it had flash if you pay {2} more to cast it. (You may cast it
//! any time you could cast an instant.)
//! Ghitu Fire deals X damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::GhituFire
    .casting(&[CastingOption::AdditionalForFlash {
        cost: mana("{2}"),
        parts: &[],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        })])
    .card();
