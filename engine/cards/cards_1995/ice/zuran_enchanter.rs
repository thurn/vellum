// Generated from the card store by `just card header`: notes go below the end marker.
//! Zuran Enchanter {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! {2}{B}, {T}: Target player discards a card. Activate only during your turn.
// End of the generated card header.
// Provisional (unread 9ff02e14918a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZuranEnchanter
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .during_your_turn()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
    ])
    .card();
