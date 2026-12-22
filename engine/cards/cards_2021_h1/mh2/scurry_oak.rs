// Generated from the card store by `just card header`: notes go below the end marker.
//! Scurry Oak {2}{G}
//! Creature — Treefolk, 1/2
//!
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
//! Whenever one or more +1/+1 counters are put on this creature, you may create a 1/1 green
//! Squirrel creature token.
// End of the generated card header.
// Phase draft 7d0c1c9dbdf8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Scurry Oak
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::ScurryOak
    .abilities(&[
        Ability::evolve(),
        Ability::triggered(
            &const {
                Trigger::counters_put(Some(CounterKind::PlusOne), vellum_card::Subject::This)
                    .batched()
            },
        )
        .effect(&may(you(), &create_tokens(you(), &SQUIRREL, 1))),
    ])
    .card()
    .creating(&[&SQUIRREL]);
