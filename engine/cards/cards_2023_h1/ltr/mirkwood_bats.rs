// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirkwood Bats {3}{B}
//! Creature — Bat, 2/3
//!
//! Flying
//! Whenever you create or sacrifice a token, each opponent loses 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const SACRIFICES_TOKEN: Trigger = Trigger::sacrifices(Players::You, Subject::A(Filter::Token));
const CREATE_OR_SACRIFICE_TOKEN: Trigger =
    Trigger::creates_token(Players::You, Filter::Any).also(&SACRIFICES_TOKEN);

pub static CARD: CardDef = Printed::MirkwoodBats
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&CREATE_OR_SACRIFICE_TOKEN).effect(&lose_life(each_opponent(), 1))
    ])
    .card();
