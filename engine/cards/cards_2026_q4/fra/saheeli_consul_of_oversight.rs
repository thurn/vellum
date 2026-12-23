// Generated from the card store by `just card header`: notes go below the end marker.
//! Saheeli, Consul of Oversight {3}{W}{W}
//! Legendary Creature — Human Advisor, 4/4
//!
//! Flying
//! Whenever you scry or surveil, create a 1/1 colorless Thopter artifact creature token with
//! flying. This ability triggers only once each turn.
// End of the generated card header.
// Phase draft 658881a5684e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Saheeli, Consul of Oversight
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SaheeliConsulOfOversight
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::scries_or_surveils(Players::You))
            .triggers_once_each_turn()
            .effect(&create_tokens(you(), &THOPTER, 1)),
    ])
    .card()
    .creating(&[&THOPTER]);
