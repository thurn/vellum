// Generated from the card store by `just card header`: notes go below the end marker.
//! Displacer Beast {2}{U}
//! Creature — Cat Beast, 3/2
//!
//! When this creature enters, venture into the dungeon. (Enter the first room or advance to the
//! next room.)
//! Displacement — {3}{U}: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 96fbb908a36c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisplacerBeast
    .abilities(&[
        when_enters(&venture(you())),
        Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&return_to_hand(this())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Displacement")])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
