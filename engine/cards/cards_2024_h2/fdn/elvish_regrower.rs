// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Regrower {2}{G}{G}
//! Creature — Elf Druid, 4/3
//!
//! When this creature enters, return target permanent card from your graveyard to your hand.
// End of the generated card header.
// Phase draft de28b0b8578b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishRegrower
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
