// Generated from the card store by `just card header`: notes go below the end marker.
//! Profane Memento {1}
//! Artifact
//!
//! Whenever a creature card is put into an opponent's graveyard from anywhere, you gain 1 life.
// End of the generated card header.
// Provisional (unread b8f6eba82b45, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProfaneMemento
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
            .whose(Players::EachOpponent)
        },
    )
    .effect(&gain_life(you(), 1))])
    .card();
