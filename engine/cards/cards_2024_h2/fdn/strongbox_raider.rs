// Generated from the card store by `just card header`: notes go below the end marker.
//! Strongbox Raider {2}{R}{R}
//! Creature — Orc Pirate, 5/2
//!
//! Raid — When this creature enters, if you attacked this turn, exile the top two cards of your
//! library. Choose one of them. Until the end of your next turn, you may play that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrongboxRaider
    .abilities(&[when_enters(&sequence(&[
        exile(top_of_library(&you(), 2)),
        choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))
    .only_if(&Condition::AttackedThisTurn(you()))])
    .flavor_words(&[FlavorWord::new(0, "Raid")])
    .card();

