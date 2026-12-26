// Generated from the card store by `just card header`: notes go below the end marker.
//! Dovin's Acuity {1}{W}{U}
//! Enchantment
//!
//! When this enchantment enters, you gain 2 life and draw a card.
//! Whenever you cast an instant spell during your main phase, you may return this enchantment to
//! its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSTANT_IN_MAIN: Trigger =
    Trigger::casts(Players::You, Filter::Types(Types::INSTANT));

pub static CARD: CardDef = Printed::DovinsAcuity
    .abilities(&[
        when_enters(&sequence(&[gain_life(you(), 2), draw(you(), 1)])),
        INSTANT_IN_MAIN
            .while_(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Phase(TurnPhase::Main),
            })
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
