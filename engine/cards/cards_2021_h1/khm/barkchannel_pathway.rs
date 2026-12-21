// Generated from the card store by `just card header`: notes go below the end marker.
//! Barkchannel Pathway
//! Land
//!
//! {T}: Add {G}.
//!
//! Tidechannel Pathway
//! Land
//!
//! {T}: Add {U}.
// End of the generated card header.
// Phase draft 9d9fc27e8bc7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BarkchannelPathway,
    PrintedShape::BarkchannelPathway,
    &[
        Printed::BarkchannelPathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))]),
        Printed::TidechannelPathway
            .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))]),
    ],
);
