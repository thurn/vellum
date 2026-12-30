// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Flood {3}{R}
//! Sorcery
//!
//! Buyback—Pay 3 life, Discard a card at random. (You may pay 3 life and discard a card at random
//! in addition to any other costs as you cast this spell. If you do, put this card into your hand
//! as it resolves.)
//! Destroy target land.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneFlood
    .casting(&[CastingOption::BuybackParts {
        cost: ManaCost::NONE,
        parts: &[CostPart::Life(3), CostPart::discard_at_random(1)],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(land()))
        .effect(&destroy(target()))])
    .card();
