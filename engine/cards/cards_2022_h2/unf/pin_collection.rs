// Generated from the card store by `just card header`: notes go below the end marker.
//! Pin Collection {X}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, you may put an ability sticker with ticket cost X or less on it
//! without paying that sticker's ticket cost.
//! Equipped creature gets +1/+1 and has all abilities of ability stickers on this Equipment.
//! Equip {2}
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PinCollection
    .abilities(&[
        when_enters(&may_put_free_ability_sticker_within_x(this())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::StickerAbilities(&Objects::This),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
