// Generated from the card store by `just card header`: notes go below the end marker.
//! Zuran Enchanter {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! {2}{B}, {T}: Target player discards a card. Activate only during your turn.
// End of the generated card header.
// Phase draft 9ff02e14918a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZuranEnchanter
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .during_your_turn()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
    ])
    .card();
