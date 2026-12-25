// Generated from the card store by `just card header`: notes go below the end marker.
//! Gleancrawler {3}{B/G}{B/G}{B/G}
//! Creature — Insect Horror, 6/6
//!
//! ({B/G} can be paid with either {B} or {G}.)
//! Trample
//! At the beginning of your end step, return to your hand all creature cards in your graveyard that
//! were put there from the battlefield this turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gleancrawler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&return_to_hand(
            cards_in(
                Zone::Graveyard,
                &you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::PutIntoGraveyardThisTurn {
                        from: Some(Zone::Battlefield),
                    },
                ]),
            ),
        )),
    ])
    .card();
