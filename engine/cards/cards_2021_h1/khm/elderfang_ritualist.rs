// Generated from the card store by `just card header`: notes go below the end marker.
//! Elderfang Ritualist {2}{B}
//! Creature — Elf Cleric, 3/1
//!
//! When this creature dies, return another target Elf card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 101f9675ebdb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElderfangRitualist
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(
            &TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Subtype(Subtype::Elf), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&return_to_hand(target()))])
    .card();
