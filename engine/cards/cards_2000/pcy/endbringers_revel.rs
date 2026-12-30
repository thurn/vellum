// Generated from the card store by `just card header`: notes go below the end marker.
//! Endbringer's Revel {2}{B}
//! Enchantment
//!
//! {4}: Return target creature card from a graveyard to its owner's hand. Any player may activate
//! this ability but only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EndbringersRevel
    .abilities(&[Ability::activated(Cost::mana(mana("{4}")))
        .any_player()
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&return_to_hand(target()))])
    .card();
