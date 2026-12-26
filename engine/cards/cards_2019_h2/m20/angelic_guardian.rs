// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Guardian {4}{W}{W}
//! Creature — Angel, 5/5
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Whenever one or more creatures you control attack, they gain indestructible until end of turn.
//! (Damage and effects that say "destroy" don't destroy them.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicGuardian
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        creature(),
        Declared::ANY,
    ))
    .effect(&modify(
        Objects::Carried,
        &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        Duration::EndOfTurn,
    ))])
    .card();
