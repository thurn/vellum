// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravedigger {3}{B}
//! Creature — Zombie, 2/2
//!
//! When this creature enters, you may return target creature card from your graveyard to your hand.
// End of the generated card header.
// Phase draft f3fbb0717129: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gravedigger
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
