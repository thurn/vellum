// Generated from the card store by `just card header`: notes go below the end marker.
//! From Beyond {3}{G}
//! Enchantment
//!
//! Devoid (This card has no color.)
//! At the beginning of your upkeep, create a 1/1 colorless Eldrazi Scion creature token. It has
//! "Sacrifice this token: Add {C}."
//! {1}{G}, Sacrifice this enchantment: Search your library for an Eldrazi card, reveal it, put it
//! into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread a0020a917b52, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef =
    Printed::FromBeyond
        .keywords(Keywords::DEVOID)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&create_tokens(you(), &ELDRAZI_SCION, 1)),
            Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::SACRIFICE])).effect(&search(
                you(),
                Filter::Subtype(Subtype::Eldrazi),
                Found::RevealToHand,
            )),
        ])
        .card()
        .creating(&[&ELDRAZI_SCION]);
