// Generated from the card store by `just card header`: notes go below the end marker.
//! Hopeful Vigil {1}{W}
//! Enchantment
//!
//! When this enchantment enters, create a 2/2 white Knight creature token with vigilance.
//! When this enchantment is put into a graveyard from the battlefield, scry 2.
//! {2}{W}: Sacrifice this enchantment.
// End of the generated card header.
// Phase draft ea1f4263277d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Hopeful Vigil
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::HopefulVigil
    .abilities(&[
        when_enters(&create_tokens(you(), &KNIGHT, 1)),
        Ability::triggered(&Trigger::DIES).effect(&scry(you(), 2)),
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&sacrifice(this())),
    ])
    .card()
    .creating(&[&KNIGHT]);
