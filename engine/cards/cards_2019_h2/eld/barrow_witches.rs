// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrow Witches {4}{B}
//! Creature — Human Warlock, 3/4
//!
//! When this creature enters, return target Knight card from your graveyard to your hand.
// End of the generated card header.
// Phase draft fee75f9fed1f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
