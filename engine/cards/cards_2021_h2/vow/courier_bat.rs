// Generated from the card store by `just card header`: notes go below the end marker.
//! Courier Bat {2}{B}
//! Creature — Bat, 2/2
//!
//! Flying
//! When this creature enters, if you gained life this turn, return up to one target creature card
//! from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 3c01e228515f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CourierBat
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
