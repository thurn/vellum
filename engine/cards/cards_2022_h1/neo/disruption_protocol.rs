// Generated from the card store by `just card header`: notes go below the end marker.
//! Disruption Protocol {U}{U}
//! Instant
//!
//! As an additional cost to cast this spell, tap an untapped artifact you control or pay {1}.
//! Counter target spell.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TAP_ARTIFACT: CostPart = CostPart::tap_n(Filter::Types(Types::ARTIFACT), 1);

pub static CARD: CardDef = Printed::DisruptionProtocol
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&TAP_ARTIFACT),
        Cost::mana(ManaCost::generic(1)),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .card();
