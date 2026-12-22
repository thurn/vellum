// Generated from the card store by `just card header`: notes go below the end marker.
//! Knowledge Seeker {1}{U}
//! Creature — Fox Spirit, 2/1
//!
//! Vigilance
//! Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
//! When this creature dies, create a Clue token. (It's an artifact with "{2}, Sacrifice this token:
//! Draw a card.")
// End of the generated card header.
// Phase draft d464bfeebd88: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::CLUE;

pub static CARD: CardDef =
    Printed::KnowledgeSeeker
        .keywords(Keywords::VIGILANCE)
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
            Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &CLUE, 1)),
        ])
        .card()
        .creating(&[&CLUE]);
