// Generated from the card store by `just card header`: notes go below the end marker.
//! Whisper, Blood Liturgist {3}{B}
//! Legendary Creature — Human Cleric, 2/2
//!
//! {T}, Sacrifice two creatures: Return target creature card from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (unread 5b4c0028f9f8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhisperBloodLiturgist
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_n(Filter::Types(Types::CREATURE), 2),
    ]))
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    ))
    .effect(&return_to_battlefield(target()))])
    .card();
