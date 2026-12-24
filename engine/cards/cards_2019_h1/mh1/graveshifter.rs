// Generated from the card store by `just card header`: notes go below the end marker.
//! Graveshifter {3}{B}
//! Creature — Shapeshifter, 2/2
//!
//! Changeling (This card is every creature type.)
//! When this creature enters, you may return target creature card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 72cd21208e67: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Graveshifter
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
