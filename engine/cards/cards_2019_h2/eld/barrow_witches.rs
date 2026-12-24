// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrow Witches {4}{B}
//! Creature — Human Warlock, 3/4
//!
//! When this creature enters, return target Knight card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread fee75f9fed1f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrowWitches
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Subtype(Subtype::Knight),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
