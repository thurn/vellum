// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Squire {1}{W}
//! Creature — Cat Soldier, 2/2
//!
//! When this creature enters, return target artifact card with mana value 1 or less from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread 88b35a0b52d8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninSquire
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                mana_value_at_most(1),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
