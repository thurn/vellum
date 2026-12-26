// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildfire Elemental {2}{R}{R}
//! Creature — Elemental, 3/3
//!
//! Whenever an opponent is dealt noncombat damage, creatures you control get +1/+0 until end of
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

const NONCOMBAT: Trigger = Trigger::deals_damage(
    Subject::A(Filter::Any),
    Dealing::Noncombat,
    DealtTo::Player,
)
.whose(Players::EachOpponent);

pub static CARD: CardDef = Printed::WildfireElemental
    .abilities(&[Ability::triggered(&NONCOMBAT).effect(&modify(
        permanents(creature_you_control()),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
