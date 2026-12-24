// Generated from the card store by `just card header`: notes go below the end marker.
//! Dowsing Shaman {4}{G}
//! Creature — Centaur Shaman, 3/4
//!
//! {2}{G}, {T}: Return target enchantment card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 13e13620b47a, rulings, ui): `just set debt` says what is left to settle.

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
