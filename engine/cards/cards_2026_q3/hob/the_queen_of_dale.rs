// Generated from the card store by `just card header`: notes go below the end marker.
//! The Queen of Dale {1}{W}
//! Legendary Creature — Human Noble, 2/1
//!
//! Whenever an opponent casts their first noncreature spell each turn, you recruit. (Draw a card,
//! then discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature
//! token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HUMAN_SOLDIER, recruit};

pub static CARD: CardDef = Printed::TheQueenOfDale
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::EachOpponent, noncreature())
            .numbered(CastNumber::ByCasterMatching(1)),
    )
    .effect(&recruit())])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
