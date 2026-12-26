// Generated from the card store by `just card header`: notes go below the end marker.
//! Syndicate Heavy {2}{W/B}{W/B}
//! Creature — Giant Rogue, 4/4
//!
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
//! At the beginning of each end step, if you gained 4 or more life this turn, investigate. (Create
//! a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread 798964c06ed7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::SyndicateHeavy
    .abilities(&[
        Ability::EXTORT,
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&investigate()),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
