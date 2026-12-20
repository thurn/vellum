// Generated from the card store by `just card header`: notes go below the end marker.
//! Eternal Witness {1}{G}{G}
//! Creature — Human Shaman, 2/1
//!
//! When this creature enters, you may return target card from your graveyard to your hand.
// End of the generated card header.
// Phase draft fa76d1216179: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EternalWitness
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
