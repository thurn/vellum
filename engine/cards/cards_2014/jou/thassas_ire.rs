// Generated from the card store by `just card header`: notes go below the end marker.
//! Thassa's Ire {U}
//! Enchantment
//!
//! {3}{U}: You may tap or untap target creature.
// End of the generated card header.
// Provisional (unread e938c50d72f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThassasIre
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}")))
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &if_else(
                Condition::Is(target(), Filter::Tapped),
                &Effect::Untap(target()),
                &Effect::Tap(target()),
            ),
        ))])
    .card();
