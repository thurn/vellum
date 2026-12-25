// Generated from the card store by `just card header`: notes go below the end marker.
//! Moriok Scavenger {3}{B}
//! Creature — Human Rogue, 2/3
//!
//! When this creature enters, you may return target artifact creature card from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (unread 5d0caca67ef0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoriokScavenger
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
