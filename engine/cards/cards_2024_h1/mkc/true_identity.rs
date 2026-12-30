// Generated from the card store by `just card header`: notes go below the end marker.
//! True Identity {1}{W}
//! Enchantment
//!
//! Whenever this enchantment or another permanent you control is turned face up, scry 1, then draw
//! a card. This ability triggers only once each turn.
//! Disguise {W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it
//! face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrueIdentity
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                TriggerEvent::TurnedFaceUp,
                vellum_card::Subject::ThisOr(Filter::Whose(&Players::You)),
            )
        },
    )
    .triggers_once_each_turn()
    .effect(&sequence(&[scry(you(), 1), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{W}")))])
    .card();
