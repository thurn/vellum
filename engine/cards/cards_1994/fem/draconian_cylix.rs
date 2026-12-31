// Generated from the card store by `just card header`: notes go below the end marker.
//! Draconian Cylix {3}
//! Artifact
//!
//! {2}, {T}, Discard a card at random: Regenerate target creature.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DraconianCylix
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::TAP, CostPart::discard_at_random(1)],
    ))
    .target(&TargetSpec::creature())
    .effect(&regenerate(target()))])
    .card();
