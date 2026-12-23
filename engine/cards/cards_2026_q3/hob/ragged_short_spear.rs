// Generated from the card store by `just card header`: notes go below the end marker.
//! Ragged Short Spear {1}{R}
//! Artifact — Equipment
//!
//! When this Equipment enters, you may discard a card. If you do, draw two cards.
//! Equipped creature gets +2/+0.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft bef7da7bf943: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaggedShortSpear
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 2)),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
