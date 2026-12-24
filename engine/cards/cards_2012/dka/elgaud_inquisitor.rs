// Generated from the card store by `just card header`: notes go below the end marker.
//! Elgaud Inquisitor {3}{W}
//! Creature — Human Cleric, 2/2
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! When this creature dies, create a 1/1 white Spirit creature token with flying.
// End of the generated card header.
// Provisional (unread d2a1152dab03, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elgaud Inquisitor
static SPIRIT: CardDef = Token::SpiritTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ElgaudInquisitor
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &SPIRIT, 1))])
    .card()
    .creating(&[&SPIRIT]);
