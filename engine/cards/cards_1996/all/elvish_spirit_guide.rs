// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Spirit Guide {2}{G}
//! Creature — Elf Spirit, 2/2
//!
//! Exile this card from your hand: Add {G}.
// End of the generated card header.
// Provisional (unread d167c32a6827, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishSpiritGuide
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::This(CostAction::Exile)]),
        ManaSet::one(ManaColor::Green),
    )
    .in_hand()])
    .card();
