// Generated from the card store by `just card header`: notes go below the end marker.
//! Funnel-Web Recluse {4}{G}
//! Creature — Spider, 3/5
//!
//! Reach
//! Morbid — When this creature enters, if a creature died this turn, investigate. (Create a Clue
//! token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread 1b60b75bb344, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::FunnelWebRecluse
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&investigate())])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card()
    .creating(&[&crate::tokens::CLUE]);
