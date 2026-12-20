// Generated from the card store by `just card header`: notes go below the end marker.
//! Cartographer {2}{G}
//! Creature — Human, 2/2
//!
//! When this creature enters, you may return target land card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 40cdb220ac1c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cartographer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
