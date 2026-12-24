// Generated from the card store by `just card header`: notes go below the end marker.
//! Strongarm Thug {2}{B}
//! Creature — Human Mercenary, 1/1
//!
//! When this creature enters, you may return target Mercenary card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (unread ae501189ced0, rulings, ui): `just set debt` says what is left to settle.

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
