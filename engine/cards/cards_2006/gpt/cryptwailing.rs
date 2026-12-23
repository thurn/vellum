// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptwailing {3}{B}
//! Enchantment
//!
//! {1}, Exile two creature cards from your graveyard: Target player discards a card. Activate only
//! as a sorcery.
// End of the generated card header.
// Phase draft b765bce83773: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cryptwailing
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::exile(
            2,
            Zone::Graveyard,
            Filter::Types(Types::CREATURE),
        )],
    ))
    .as_a_sorcery()
    .target(&TargetSpec::player())
    .effect(&discard(target_player(), 1))])
    .card();
