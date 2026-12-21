// Generated from the card store by `just card header`: notes go below the end marker.
//! Sourbread Auntie {2}{R}{R}
//! Creature — Goblin Warrior, 4/3
//!
//! When this creature enters, you may blight 2. If you do, create two 1/1 black and red Goblin
//! creature tokens. (To blight 2, put two -1/-1 counters on a creature you control.)
// End of the generated card header.
// Phase draft 473940def1c0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Sourbread Auntie
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::SourbreadAuntie
    .abilities(&[when_enters(&sequence(&[
        may(
            you(),
            &Effect::Keyword(&KeywordEffect::Blight {
                player: Players::You,
                count: Amount::Fixed(2),
            }),
        ),
        if_then(Condition::Did, &create_tokens(you(), &GOBLIN, 2)),
    ]))])
    .card()
    .creating(&[&GOBLIN]);
