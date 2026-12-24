// Generated from the card store by `just card header`: notes go below the end marker.
//! Boulder Salvo {4}{R}
//! Sorcery
//!
//! Surge {1}{R} (You may cast this spell for its surge cost if you or a teammate has cast another
//! spell this turn.)
//! Boulder Salvo deals 4 damage to target creature.
// End of the generated card header.
// Provisional (unread d9f1772a4b06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoulderSalvo
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .casting(&[CastingOption::keyed(CostKeyword::Surge, mana("{1}{R}"))])
    .card();
