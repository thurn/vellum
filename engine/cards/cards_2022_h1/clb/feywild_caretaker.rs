// Generated from the card store by `just card header`: notes go below the end marker.
//! Feywild Caretaker {4}{U}
//! Creature — Orc Wizard, 3/4
//!
//! When this creature enters, you take the initiative.
//! At the beginning of your end step, if you have the initiative, create a 1/1 blue Faerie Dragon
//! creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PlayerDesignation;

static FAERIE_DRAGON: CardDef = Token::FaerieDragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::FeywildCaretaker
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&take_initiative(you())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Holds(
                Players::You,
                PlayerDesignation::Initiative,
            ))
            .effect(&create_tokens(you(), &FAERIE_DRAGON, 1)),
    ])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
        &FAERIE_DRAGON,
    ]);
