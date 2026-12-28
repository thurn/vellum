// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Researcher {3}{R}
//! Creature — Goblin Wizard, 3/3
//!
//! When this creature enters, exile the top card of your library. During any turn you attacked with
//! this creature, you may play that card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinResearcher
    .abilities(&[when_enters(&sequence(&[
        exile_linked(top_of_library(&Players::You, 1)),
        permit_cast(
            you(),
            those(),
            Duration::Indefinite,
            CastTerms::PLAIN
                .played()
                .only_if(&Condition::AttackedWithThis(Players::You)),
        ),
    ]))])
    .card();
