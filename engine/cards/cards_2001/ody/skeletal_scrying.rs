// Generated from the card store by `just card header`: notes go below the end marker.
//! Skeletal Scrying {X}{B}
//! Instant
//!
//! As an additional cost to cast this spell, exile X cards from your graveyard.
//! You draw X cards and you lose X life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkeletalScrying
    .additional_cost(&[CostPart::exile_x_from_graveyard(Filter::Any)])
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::X,
        },
        Effect::LoseLife {
            player: you(),
            amount: Amount::X,
        },
    ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
