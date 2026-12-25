// Generated from the card store by `just card header`: notes go below the end marker.
//! Calamity Bearer {2}{R}{R}
//! Creature — Giant Berserker, 3/4
//!
//! If a Giant source you control would deal damage to a permanent or player, it deals double that
//! damage to that permanent or player instead.
// End of the generated card header.
// Provisional (unread 7ef2c8148610, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CalamityBearer
    .abilities(&[Ability::replacing(&damage_times(
        &const {
            DamageMatch {
                source: Filter::All(&[
                    Filter::Subtype(Subtype::Giant),
                    Filter::Whose(&Players::You),
                ]),
                to: None,
                combat: None,
            }
        },
        2,
    ))])
    .card();
