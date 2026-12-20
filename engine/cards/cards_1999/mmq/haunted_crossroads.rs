// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunted Crossroads {2}{B}
//! Enchantment
//!
//! {B}: Put target creature card from your graveyard on top of your library.
// End of the generated card header.
// Phase draft c7610212d55b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HauntedCrossroads
    .abilities(&[Ability::activated(Cost::mana(mana("{B}")))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
