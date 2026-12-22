// Generated from the card store by `just card header`: notes go below the end marker.
//! Prince Imrahil the Fair {W}{U}
//! Legendary Creature — Human Noble, 2/2
//!
//! Whenever you draw your second card each turn, create a 1/1 white Human Soldier creature token.
// End of the generated card header.
// Phase draft 994b6af670d9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Prince Imrahil the Fair
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef =
    Printed::PrinceImrahilTheFair
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
        ])
        .card()
        .creating(&[&HUMAN_SOLDIER]);
