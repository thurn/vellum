// Generated from the card store by `just card header`: notes go below the end marker.
//! Omen of the Dead {B}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, return target creature card from your graveyard to your hand.
//! {2}{B}, Sacrifice this enchantment: Scry 2.
// End of the generated card header.
// Phase draft 00bc26bed10d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OmenOfTheDead
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::SACRIFICE]))
            .effect(&scry(you(), 2)),
    ])
    .card();
