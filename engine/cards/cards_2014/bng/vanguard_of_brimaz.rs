// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanguard of Brimaz {W}{W}
//! Creature — Cat Soldier, 2/2
//!
//! Vigilance
//! Heroic — Whenever you cast a spell that targets this creature, create a 1/1 white Cat Soldier
//! creature token with vigilance.
// End of the generated card header.
// Provisional (unread b24bf014030c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Vanguard of Brimaz
static CAT_SOLDIER: CardDef = Token::CatSoldierToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::VanguardOfBrimaz
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&create_tokens(you(), &CAT_SOLDIER, 1)),
    ])
    .card()
    .creating(&[&CAT_SOLDIER]);
