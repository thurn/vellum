// Generated from the card store by `just card header`: notes go below the end marker.
//! Liability {1}{B}{B}
//! Enchantment
//!
//! Whenever a nontoken permanent is put into a player's graveyard from the battlefield, that player
//! loses 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Liability
    .abilities(&[Ability::triggered(
        &Trigger::put_into_graveyard_from(
            ZoneSet::BATTLEFIELD,
            vellum_card::Subject::A(Filter::Not(&Filter::Token)),
        )
        .whose(Players::EachPlayer),
    )
    .effect(&lose_life(that_player(), 1))])
    .card();
