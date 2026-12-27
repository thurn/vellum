// Generated from the card store by `just card header`: notes go below the end marker.
//! Sharding Sphinx {4}{U}{U}
//! Artifact Creature — Sphinx, 4/4
//!
//! Flying
//! Whenever an artifact creature you control deals combat damage to a player, you may create a 1/1
//! blue Thopter artifact creature token with flying.
// End of the generated card header.
// Provisional (unread c21aeda8ada7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sharding Sphinx
use vellum_card::{Dealing, DealtTo, Subject};
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ShardingSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&may(you(), &create_tokens(you(), &THOPTER, 1)))])
    .card()
    .creating(&[&THOPTER]);
