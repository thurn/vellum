// Generated from the card store by `just card header`: notes go below the end marker.
//! Fanning the Flames {X}{R}{R}
//! Sorcery
//!
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Fanning the Flames deals X damage to any target.
// End of the generated card header.
// Provisional (unread bc0374e52619, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::FanningTheFlames
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        })])
    .casting(&[CastingOption::Buyback(mana("{3}"))])
    .card();
