// Generated from the card store by `just card header`: notes go below the end marker.
//! Girder Goons {4}{B}
//! Creature — Ogre Warrior, 4/4
//!
//! When this creature dies, create a tapped 2/2 black Rogue creature token.
//! Blitz {3}{B} (If you cast this spell for its blitz cost, it gains haste and "When this creature
//! dies, draw a card." Sacrifice it at the beginning of the next end step.)
// End of the generated card header.
// Provisional (unread fe07d7c24066, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Girder Goons
static ROGUE: CardDef = Token::RogueToken.card();

pub static CARD: CardDef = Printed::GirderGoons
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tapped_tokens(you(), &ROGUE, 1)),
        Ability::blitz(),
        Ability::BLITZ_DRAW,
    ])
    .casting(&[CastingOption::Blitz {
        cost: mana("{3}{B}"),
        parts: &[],
    }])
    .card()
    .creating(&[&ROGUE]);
