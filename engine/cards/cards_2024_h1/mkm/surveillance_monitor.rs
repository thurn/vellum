// Generated from the card store by `just card header`: notes go below the end marker.
//! Surveillance Monitor {3}{U}
//! Creature — Vedalken Detective, 3/3
//!
//! When this creature enters, you may collect evidence 4. (Exile cards with total mana value 4 or
//! greater from your graveyard.)
//! Whenever you collect evidence, create a 1/1 colorless Thopter artifact creature token with
//! flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THOPTER: CardDef = Token::ThopterTokenC11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SurveillanceMonitor
    .abilities(&[
        when_enters(&may_pay_cost(you(), Cost::collect_evidence(4))),
        Ability::triggered(&Trigger::COLLECTS_EVIDENCE).effect(&create_tokens(you(), &THOPTER, 1)),
    ])
    .card()
    .creating(&[&THOPTER]);
