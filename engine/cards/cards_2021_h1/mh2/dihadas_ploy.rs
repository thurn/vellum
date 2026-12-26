// Generated from the card store by `just card header`: notes go below the end marker.
//! Dihada's Ploy {1}{U}{B}
//! Instant
//!
//! Draw two cards, then discard a card. You gain life equal to the number of cards you've discarded
//! this turn.
//! Jump-start (You may cast this card from your graveyard by discarding a card in addition to
//! paying its other costs. Then exile this card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DihadasPloy
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        discard(you(), 1),
        Effect::GainLife {
            player: you(),
            amount: Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .casting(&[CastingOption::keyed(CostKeyword::JumpStart, ManaCost::NONE)])
    .card();
