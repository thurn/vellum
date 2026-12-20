// Generated from the card store by `just card header`: notes go below the end marker.
//! Dowsing Shaman {4}{G}
//! Creature — Centaur Shaman, 3/4
//!
//! {2}{G}, {T}: Return target enchantment card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 13e13620b47a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DowsingShaman
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
