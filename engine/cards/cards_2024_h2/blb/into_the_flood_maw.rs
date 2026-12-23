// Generated from the card store by `just card header`: notes go below the end marker.
//! Into the Flood Maw {U}
//! Instant
//!
//! Gift a tapped Fish (You may promise an opponent a gift as you cast this spell. If you do, they
//! create a tapped 1/1 blue Fish creature token before its other effects.)
//! Return target creature an opponent controls to its owner's hand. If the gift was promised,
//! instead return target nonland permanent an opponent controls to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{FISH, GIFT_A_TAPPED_FISH};

pub static CARD: CardDef = Printed::IntoTheFloodMaw
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ]))
            .unless_paid(CastingKind::Gift),
            TargetSpec::permanent(Filter::All(&[
                nonland(),
                Filter::Whose(&Players::EachOpponent),
            ]))
            .if_paid(CastingKind::Gift),
        ])
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_TAPPED_FISH),
            if_else(
                Condition::Paid(CastingKind::Gift),
                &return_to_hand(nth_target(1)),
                &return_to_hand(target()),
            ),
        ]))])
    .casting(&[CastingOption::Gift])
    .card()
    .creating(&[&FISH]);
