// Generated from the card store by `just card header`: notes go below the end marker.
//! Deus of Calamity {R/G}{R/G}{R/G}{R/G}{R/G}
//! Creature — Spirit Avatar, 6/6
//!
//! Trample
//! Whenever this creature deals 6 or more damage to an opponent, destroy target land that player
//! controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::DeusOfCalamity
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(
        &const { Trigger::deals_at_least_to_player(Subject::This, 6).whose(Players::EachOpponent) },
    )
    .target(&TargetSpec::permanent(land()).that_player_controls())
    .effect(&destroy(target()))])
    .card();
