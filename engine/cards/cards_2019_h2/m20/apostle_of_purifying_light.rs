// Generated from the card store by `just card header`: notes go below the end marker.
//! Apostle of Purifying Light {1}{W}
//! Creature — Human Cleric, 2/1
//!
//! Protection from black (This creature can't be blocked, targeted, dealt damage, enchanted, or
//! equipped by anything black.)
//! {2}: Exile target card from a graveyard.
// End of the generated card header.
// Phase draft 1e62b726f37e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ApostleOfPurifyingLight
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile(target())),
    ])
    .card();
