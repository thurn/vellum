// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Harvest {1}{B}
//! Instant
//!
//! Return target creature card from your graveyard to your hand.
//! Recover {2}{B} (When a creature is put into your graveyard from the battlefield, you may pay
//! {2}{B}. If you do, return this card from your graveyard to your hand. Otherwise, exile this
//! card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimHarvest
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::recover(Cost::mana(mana("{2}{B}"))),
    ])
    .card();
