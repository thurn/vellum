// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunted Crossroads {2}{B}
//! Enchantment
//!
//! {B}: Put target creature card from your graveyard on top of your library.
// End of the generated card header.
// Provisional (unread c7610212d55b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HauntedCrossroads
    .abilities(&[Ability::activated(Cost::mana(mana("{B}")))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
