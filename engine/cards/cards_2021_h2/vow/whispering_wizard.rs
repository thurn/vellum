// Generated from the card store by `just card header`: notes go below the end marker.
//! Whispering Wizard {3}{U}
//! Creature — Human Wizard, 3/2
//!
//! Whenever you cast a noncreature spell, create a 1/1 white Spirit creature token with flying.
//! This ability triggers only once each turn.
// End of the generated card header.
// Phase draft 4ea590f9d110: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Whispering Wizard
static SPIRIT: CardDef = Token::SpiritTokenW11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::WhisperingWizard
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .triggers_once_each_turn()
            .effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
