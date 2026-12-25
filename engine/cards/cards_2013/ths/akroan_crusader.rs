// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroan Crusader {R}
//! Creature — Human Soldier, 1/1
//!
//! Heroic — Whenever you cast a spell that targets this creature, create a 1/1 red Soldier creature
//! token with haste. (It can attack and {T} as soon as it comes under your control.)
// End of the generated card header.
// Provisional (unread d1db654485bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Akroan Crusader
static SOLDIER: CardDef = Token::SoldierTokenR.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::AkroanCrusader
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);
