// Generated from the card store by `just card header`: notes go below the end marker.
//! Magitek Armor {3}{W}
//! Artifact — Vehicle, 4/4
//!
//! When this Vehicle enters, create a 1/1 colorless Hero creature token.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Phase draft 5cccb784a70e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Magitek Armor
static HERO: CardDef = Token::HeroToken.card();

pub static CARD: CardDef = Printed::MagitekArmor
    .abilities(&[
        when_enters(&create_tokens(you(), &HERO, 1)),
        Ability::crew(1),
    ])
    .card()
    .creating(&[&HERO]);
