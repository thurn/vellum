// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter Eladrin {2}{U}
//! Creature — Faerie Elf Wizard, 2/2
//!
//! Gust of Wind — When this creature enters, return up to one other target creature to its owner's
//! hand.
// End of the generated card header.
// Provisional (unread 29b92afdc911, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WinterEladrin
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other(),
        )
        .effect(&return_to_hand(target()))])
    .flavor_words(&[FlavorWord::new(0, "Gust of Wind")])
    .card();
