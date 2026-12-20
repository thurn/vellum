// Generated from the card store by `just card header`: notes go below the end marker.
//! Morbius the Living Vampire {2}{U}{B}
//! Legendary Creature — Vampire Scientist Villain, 3/1
//!
//! Flying, vigilance, lifelink
//! {U}{B}, Exile this card from your graveyard: Look at the top three cards of your library. Put
//! one of them into your hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Phase draft 504eda106c20: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MorbiusTheLivingVampire
    .keywords(
        Keywords::FLYING
            .union(Keywords::LIFELINK)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}{B}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .in_graveyard()
    .effect(&dig(you(), 3, taken_into_hand(1), LibraryOrder::Any))])
    .card();
