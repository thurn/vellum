// Generated from the card store by `just card header`: notes go below the end marker.
//! Sibsig Muckdraggers {8}{B}
//! Creature — Zombie, 3/6
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! When this creature enters, return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 58eb69db6717, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SibsigMuckdraggers
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
