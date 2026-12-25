// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderous Wrath {4}{R}{R}
//! Instant
//!
//! Thunderous Wrath deals 5 damage to any target.
//! Miracle {R} (You may cast this card for its miracle cost when you draw it if it's the first card
//! you drew this turn.)
// End of the generated card header.
// Provisional (unread 57f2d691c7f1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderousWrath
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(5)),
        Ability::miracle(),
    ])
    .casting(&[CastingOption::Miracle(mana("{R}"))])
    .card();
