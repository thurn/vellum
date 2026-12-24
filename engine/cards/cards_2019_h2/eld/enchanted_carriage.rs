// Generated from the card store by `just card header`: notes go below the end marker.
//! Enchanted Carriage {5}
//! Artifact — Vehicle, 4/4
//!
//! When this Vehicle enters, create two 1/1 white Mouse creature tokens.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 2c34cb875834, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Enchanted Carriage
static MOUSE: CardDef = Token::MouseToken.card();

pub static CARD: CardDef = Printed::EnchantedCarriage
    .abilities(&[
        when_enters(&create_tokens(you(), &MOUSE, 2)),
        Ability::crew(2),
    ])
    .card()
    .creating(&[&MOUSE]);
