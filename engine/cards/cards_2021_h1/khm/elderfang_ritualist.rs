// Generated from the card store by `just card header`: notes go below the end marker.
//! Elderfang Ritualist {2}{B}
//! Creature — Elf Cleric, 3/1
//!
//! When this creature dies, return another target Elf card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 101f9675ebdb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
