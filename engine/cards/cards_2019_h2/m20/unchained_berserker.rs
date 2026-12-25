// Generated from the card store by `just card header`: notes go below the end marker.
//! Unchained Berserker {1}{R}
//! Creature — Human Berserker, 1/1
//!
//! Protection from white (This creature can't be blocked, targeted, dealt damage, enchanted, or
//! equipped by anything white.)
//! This creature gets +2/+0 as long as it's attacking.
// End of the generated card header.
// Provisional (unread 120140c92a81, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnchainedBerserker
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(this(), Filter::Attacking)),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
    ])
    .card();
