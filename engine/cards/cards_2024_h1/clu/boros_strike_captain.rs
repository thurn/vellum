// Generated from the card store by `just card header`: notes go below the end marker.
//! Boros Strike-Captain {1}{R/W}{R/W}
//! Creature — Minotaur Soldier, 3/3
//!
//! Battalion — Whenever this creature and at least two other creatures attack, exile the top card
//! of your library. During any turn you attacked with three or more creatures, you may play that
//! card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorosStrikeCaptain
    .abilities(&[battalion(&sequence(&[
        exile(top_of_library(&Players::You, 1)),
        permit_cast(
            you(),
            those(),
            Duration::Indefinite,
            CastTerms::PLAIN.played().only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CreaturesAttacked, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
        ),
    ]))])
    .card();
