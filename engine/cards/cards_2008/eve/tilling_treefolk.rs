// Generated from the card store by `just card header`: notes go below the end marker.
//! Tilling Treefolk {2}{G}
//! Creature — Treefolk Druid, 1/3
//!
//! When this creature enters, you may return up to two target land cards from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (unread abd68de61d81, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TillingTreefolk
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
