// Generated from the card store by `just card header`: notes go below the end marker.
//! Canyon Crab {1}{U}
//! Creature — Crab, 0/5
//!
//! {1}{U}: This creature gets +2/-2 until end of turn.
//! At the beginning of your end step, if you haven't cast a spell from your hand this turn, draw a
//! card, then discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If you haven't cast a spell from your hand this turn".
const NONE_FROM_HAND: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::SpellsCastFromHand, Span::ThisTurn),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::CanyonCrab
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, -2)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&NONE_FROM_HAND)
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
