// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Nation Occupation {2}{B}
//! Enchantment
//!
//! When this enchantment enters, create a 2/2 red Soldier creature token with firebending 1.
//! (Whenever it attacks, add {R}. This mana lasts until end of combat.)
//! Whenever you cast a spell during an opponent's turn, create a 2/2 red Soldier creature token
//! with firebending 1.
// End of the generated card header.
// Provisional (unread 52bf8b51588e, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Fire Nation Occupation
static SOLDIER: CardDef = Token::SoldierToken.abilities(&[firebending(1)]).card();

pub static CARD: CardDef = Printed::FireNationOccupation
    .abilities(&[
        when_enters(&create_tokens(you(), &SOLDIER, 1)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .triggers_while(&Condition::TurnOf(Players::EachOpponent))
            .effect(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);
