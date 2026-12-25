// Generated from the card store by `just card header`: notes go below the end marker.
//! Usher of the Fallen {W}
//! Creature — Spirit Warrior, 2/1
//!
//! Boast — {1}{W}: Create a 1/1 white Human Warrior creature token. (Activate only if this creature
//! attacked this turn and only once each turn.)
// End of the generated card header.
// Provisional (unread 140cd99227e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Usher of the Fallen
static HUMAN_WARRIOR: CardDef = Token::HumanWarriorToken.card();

pub static CARD: CardDef = Printed::UsherOfTheFallen
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .boast()
        .effect(&create_tokens(you(), &HUMAN_WARRIOR, 1))])
    .card()
    .creating(&[&HUMAN_WARRIOR]);
