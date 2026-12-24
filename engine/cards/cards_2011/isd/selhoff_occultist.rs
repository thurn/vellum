// Generated from the card store by `just card header`: notes go below the end marker.
//! Selhoff Occultist {2}{U}
//! Creature — Human Rogue, 2/3
//!
//! Whenever this creature or another creature dies, target player mills a card.
// End of the generated card header.
// Provisional (unread ef78374d53be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelhoffOccultist
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::ThisOr(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .target(&TargetSpec::player())
    .effect(&mill(target_player(), 1))])
    .card();
