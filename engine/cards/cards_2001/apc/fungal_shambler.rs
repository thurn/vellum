// Generated from the card store by `just card header`: notes go below the end marker.
//! Fungal Shambler {4}{B}{G}{U}
//! Creature — Fungus Beast, 6/4
//!
//! Trample
//! Whenever this creature deals damage to an opponent, you draw a card and that opponent discards a
//! card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::FungalShambler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(
        &Trigger::deals_damage(Subject::This, Dealing::Any, DealtTo::Player)
            .whose(Players::EachOpponent),
    )
    .effect(&sequence(&[
        draw(you(), 1),
        discard(Players::ThatPlayer, 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
