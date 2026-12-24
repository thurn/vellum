// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyr of Dusk {1}{W}
//! Creature — Vampire Soldier, 2/1
//!
//! When this creature dies, create a 1/1 white Vampire creature token with lifelink.
// End of the generated card header.
// Provisional (unread d26ce02057e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Martyr of Dusk
static VAMPIRE: CardDef = Token::VampireToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::MartyrOfDusk
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &VAMPIRE, 1))])
    .card()
    .creating(&[&VAMPIRE]);
