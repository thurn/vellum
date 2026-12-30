// Generated from the card store by `just card header`: notes go below the end marker.
//! Worthy Cause {W}
//! Instant
//!
//! Buyback {2} (You may pay an additional {2} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! As an additional cost to cast this spell, sacrifice a creature.
//! You gain life equal to the sacrificed creature's toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorthyCause
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
    })])
    .casting(&[CastingOption::Buyback(mana("{2}"))])
    .card();
