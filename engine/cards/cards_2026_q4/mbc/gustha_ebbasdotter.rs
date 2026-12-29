// Generated from the card store by `just card header`: notes go below the end marker.
//! Gustha Ebbasdotter {3}{U}{U}
//! Legendary Creature — Human Wizard, 3/3
//!
//! Protection from red
//! Whenever you cast your first spell during each opponent's turn, draw three cards, then put two
//! cards from your hand on top of your library in any order.
// End of the generated card header.
// Provisional (unread 15d80f0f7517, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GusthaEbbasdotter
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
        }),
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(1)),
        )
        .triggers_while(&Condition::TurnOf(Players::EachOpponent))
        .effect(&sequence(&[draw(you(), 3), put_back(you(), 2)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
