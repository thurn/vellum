// Generated from the card store by `just card header`: notes go below the end marker.
//! Gods' Eye, Gate to the Reikai
//! Legendary Land
//!
//! {T}: Add {C}.
//! When Gods' Eye is put into a graveyard from the battlefield, create a 1/1 colorless Spirit
//! creature token.
// End of the generated card header.
// Provisional (unread 5ecde3b84058, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gods' Eye, Gate to the Reikai
static SPIRIT: CardDef = Token::SpiritTokenC11.card();

pub static CARD: CardDef = Printed::GodsEyeGateToTheReikai
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
