// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgari Thug {1}{B}
//! Creature — Human Warrior, 1/1
//!
//! When this creature dies, put target creature card from your graveyard on top of your library.
//! Dredge 4 (If you would draw a card, you may mill four cards instead. If you do, return this card
//! from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread c5d8c14ef7a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolgariThug
    .abilities(&[
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
        Ability::replacing(&Replacement::dredge(4)),
    ])
    .card();
