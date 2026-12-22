// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Strike Leader {2}{B}
//! Creature — Human Warrior, 3/2
//!
//! Whenever this creature attacks, create a 2/1 black Warrior creature token.
//! Dash {3}{B} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Phase draft 979ff302dfb1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Mardu Strike Leader
static WARRIOR: CardDef = Token::WarriorTokenB.card();

pub static CARD: CardDef = Printed::MarduStrikeLeader
    .abilities(&[
        whenever_attacks(&create_tokens(you(), &WARRIOR, 1)),
        Ability::dash(),
    ])
    .casting(&[CastingOption::Dash(mana("{3}{B}"))])
    .card()
    .creating(&[&WARRIOR]);
