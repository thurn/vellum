// Generated from the card store by `just card header`: notes go below the end marker.
//! Slagstone Refinery {4}
//! Artifact
//!
//! Whenever this artifact or another nontoken artifact you control is put into a graveyard from the
//! battlefield or is put into exile from the battlefield, create a tapped Powerstone token. (It's
//! an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::SlagstoneRefinery
    .abilities(&[Ability::triggered(&Trigger::of(
        vellum_card::TriggerEvent::DiesOrExiled,
        vellum_card::Subject::ThisOr(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Not(&Filter::Token),
            Filter::Whose(&Players::You),
        ])),
    ))
    .effect(&create_tapped_tokens(you(), &POWERSTONE, 1))])
    .card()
    .creating(&[&POWERSTONE]);
