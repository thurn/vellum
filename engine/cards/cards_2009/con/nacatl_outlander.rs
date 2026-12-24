// Generated from the card store by `just card header`: notes go below the end marker.
//! Nacatl Outlander {R}{G}
//! Creature — Cat Scout, 2/2
//!
//! Protection from blue
// End of the generated card header.
// Provisional (unread 5e0a57be5f77, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NacatlOutlander
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLUE,
        ))],
    })])
    .card();
