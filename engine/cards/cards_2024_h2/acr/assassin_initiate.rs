// Generated from the card store by `just card header`: notes go below the end marker.
//! Assassin Initiate {B}
//! Creature — Human Assassin, 1/1
//!
//! {1}: This creature gains your choice of flying, deathtouch, or lifelink until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHOICE: [Modification; 3] = [
    Modification::AddKeywords(Keywords::FLYING),
    Modification::AddKeywords(Keywords::DEATHTOUCH),
    Modification::AddKeywords(Keywords::LIFELINK),
];

pub static CARD: CardDef = Printed::AssassinInitiate
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify_by_choice(
            this(),
            &CHOICE,
            Duration::EndOfTurn,
        )),
    ])
    .card();
