// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Hills Blacksmith {1}{W}
//! Creature — Dwarf Artificer, 1/1
//!
//! Double strike
//! When this creature enters, create a colorless Equipment artifact token named Axe with "Equipped
//! creature gets +1/+0" and equip {2}.
// End of the generated card header.
// Provisional (unread 5f12f318d1d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Iron Hills Blacksmith
static AXE: CardDef = Token::Axe
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::equip(ManaCost::generic(2)),
    ])
    .card();

pub static CARD: CardDef = Printed::IronHillsBlacksmith
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[when_enters(&create_tokens(you(), &AXE, 1))])
    .card()
    .creating(&[&AXE]);
