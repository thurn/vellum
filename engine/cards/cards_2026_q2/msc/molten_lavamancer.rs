// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Lavamancer {2}{R}
//! Creature — Elemental Warlock Villain, 2/3
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever a source you control deals noncombat damage to one or more of your opponents during
//! your turn, you create a 1/1 red Elemental creature token. This ability triggers only once each
//! turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};
// Token printings as made by: Molten Lavamancer
static ELEMENTAL: CardDef = Token::ElementalTokenR11.card();

const YOUR_SOURCE_DAMAGES_AN_OPPONENT: Trigger =
    Trigger::deals_damage(Subject::A(yours()), Dealing::Noncombat, DealtTo::Player)
        .whose(Players::EachOpponent);

pub static CARD: CardDef = Printed::MoltenLavamancer
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&YOUR_SOURCE_DAMAGES_AN_OPPONENT)
            .only_if(&Condition::TurnOf(Players::You))
            .effect(&create_tokens(you(), &ELEMENTAL, 1))
            .triggers_once_each_turn(),
    ])
    .card()
    .creating(&[&ELEMENTAL]);
