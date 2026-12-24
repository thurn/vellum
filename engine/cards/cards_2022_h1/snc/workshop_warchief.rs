// Generated from the card store by `just card header`: notes go below the end marker.
//! Workshop Warchief {3}{G}{G}
//! Creature — Rhino Warrior, 5/3
//!
//! Trample
//! When this creature enters, you gain 3 life.
//! When this creature dies, create a 4/4 green Rhino Warrior creature token.
//! Blitz {4}{G}{G} (If you cast this spell for its blitz cost, it gains haste and "When this
//! creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
// End of the generated card header.
// Provisional (unread b3036d6eeecb, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Workshop Warchief
static RHINO_WARRIOR: CardDef = Token::RhinoWarriorToken.card();

pub static CARD: CardDef = Printed::WorkshopWarchief
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&gain_life(you(), 3)),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &RHINO_WARRIOR, 1)),
        Ability::blitz(),
        Ability::BLITZ_DRAW,
    ])
    .casting(&[CastingOption::Blitz {
        cost: mana("{4}{G}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&RHINO_WARRIOR]);
