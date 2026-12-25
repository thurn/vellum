// Generated from the card store by `just card header`: notes go below the end marker.
//! Abstruse Appropriation {2}{W}{B}
//! Instant
//!
//! Devoid (This card has no color.)
//! Exile target nonland permanent. You may cast that card for as long as it remains exiled, and you
//! may spend colorless mana as though it were mana of any color to cast that spell.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbstruseAppropriation
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(nonland()))
        .effect(&sequence(&[
            exile(target()),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.colorless_any_color(),
            ),
        ]))])
    .card();
