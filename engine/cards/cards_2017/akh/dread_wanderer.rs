// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Wanderer {B}
//! Creature — Zombie Jackal, 2/1
//!
//! This creature enters tapped.
//! {2}{B}: Return this card from your graveyard to the battlefield. Activate only as a sorcery and
//! only if you have one or fewer cards in hand.
// End of the generated card header.
// Provisional (unread 01ed739479f6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadWanderer
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::mana(mana("{2}{B}")))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::AtMost,
                Amount::Fixed(1),
            ))
            .as_a_sorcery()
            .in_graveyard()
            .effect(&return_to_battlefield(this())),
    ])
    .card();
