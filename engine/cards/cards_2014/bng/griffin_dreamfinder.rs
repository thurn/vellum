// Generated from the card store by `just card header`: notes go below the end marker.
//! Griffin Dreamfinder {3}{W}{W}
//! Creature — Griffin, 1/4
//!
//! Flying
//! When this creature enters, return target enchantment card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 0eab9f61cf53: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GriffinDreamfinder
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
