// Generated from the card store by `just card header`: notes go below the end marker.
//! Practiced Scrollsmith {R}{R/W}{W}
//! Creature — Dwarf Cleric, 3/2
//!
//! First strike
//! When this creature enters, exile target noncreature, nonland card from your graveyard. Until the
//! end of your next turn, you may cast that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PracticedScrollsmith
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            noncreature(),
            nonland(),
            Filter::Whose(&Players::You),
        ])))
        .effect(&sequence(&[
            exile(target()),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN,
            ),
        ]))])
    .card();
