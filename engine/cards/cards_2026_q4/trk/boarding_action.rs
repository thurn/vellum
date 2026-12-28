// Generated from the card store by `just card header`: notes go below the end marker.
//! Boarding Action {1}{R}
//! Sorcery
//!
//! Create a 2/1 red Klingon Warrior creature token with haste.
//! Beam me up {2}{R} (You may cast this card from your graveyard for {2}{R} if you also return a
//! creature you control to its owner's hand. Then exile this spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Boarding Action
static KLINGON_WARRIOR: CardDef = Token::KlingonWarriorToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::BoardingAction
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &KLINGON_WARRIOR, 1))])
    .casting(&[CastingOption::beam_me_up(mana("{2}{R}"))])
    .card()
    .creating(&[&KLINGON_WARRIOR]);
