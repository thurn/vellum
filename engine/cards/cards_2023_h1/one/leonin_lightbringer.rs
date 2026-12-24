// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Lightbringer {2}{W}
//! Creature — Cat Rebel, 3/2
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! As long as this creature is equipped, it gets +1/+1.
// End of the generated card header.
// Provisional (unread 1a2cddb2bdb5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninLightbringer
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
