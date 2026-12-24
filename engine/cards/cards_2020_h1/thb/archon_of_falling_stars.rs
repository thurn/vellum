// Generated from the card store by `just card header`: notes go below the end marker.
//! Archon of Falling Stars {4}{W}{W}
//! Creature — Archon, 4/4
//!
//! Flying
//! When this creature dies, you may return target enchantment card from your graveyard to the
//! battlefield.
// End of the generated card header.
// Phase draft cb09c240458f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchonOfFallingStars
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&may(you(), &return_to_battlefield(target())))])
    .card();
