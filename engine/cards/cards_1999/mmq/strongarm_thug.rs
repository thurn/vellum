// Generated from the card store by `just card header`: notes go below the end marker.
//! Strongarm Thug {2}{B}
//! Creature — Human Mercenary, 1/1
//!
//! When this creature enters, you may return target Mercenary card from your graveyard to your
//! hand.
// End of the generated card header.
// Phase draft ae501189ced0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrongarmThug
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Subtype(Subtype::Mercenary),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
