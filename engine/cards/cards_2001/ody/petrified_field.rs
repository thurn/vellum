// Generated from the card store by `just card header`: notes go below the end marker.
//! Petrified Field
//! Land
//!
//! {T}: Add {C}.
//! {T}, Sacrifice this land: Return target land card from your graveyard to your hand.
// End of the generated card header.
// Phase draft d48ae2556e7a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PetrifiedField
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(tap_and_sacrifice())
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
