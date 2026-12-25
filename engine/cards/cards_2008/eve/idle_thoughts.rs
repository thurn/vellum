// Generated from the card store by `just card header`: notes go below the end marker.
//! Idle Thoughts {3}{U}
//! Enchantment
//!
//! {2}: Draw a card if you have no cards in hand.
// End of the generated card header.
// Provisional (unread 14efb2ee3dae, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IdleThoughts
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&if_then(
            Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            ),
            &draw(you(), 1),
        ))],
    )
    .card();
