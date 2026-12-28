// Generated from the card store by `just card header`: notes go below the end marker.
//! Sound the Trumpets {1}{U}{U}
//! Instant
//!
//! Counter target spell. If that spell's mana value was 2 or less, recruit. (Draw a card, then
//! discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature
//! token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HUMAN_SOLDIER, recruit};

static RECRUIT: Effect = recruit();

pub static CARD: CardDef = Printed::SoundTheTrumpets
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            if_then(
                Condition::Compare(
                    Amount::ManaValue(target()),
                    Comparison::AtMost,
                    Amount::Fixed(2),
                ),
                &RECRUIT,
            ),
        ]))])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
