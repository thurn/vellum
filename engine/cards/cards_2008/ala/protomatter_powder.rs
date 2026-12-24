// Generated from the card store by `just card header`: notes go below the end marker.
//! Protomatter Powder {2}{U}
//! Artifact
//!
//! {4}{W}, {T}, Sacrifice this artifact: Return target artifact card from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (unread c22c8a64d72f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProtomatterPowder
    .abilities(&[Ability::activated(Cost::of(
        mana("{4}{W}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
    ))
    .effect(&return_to_battlefield(target()))])
    .card();
