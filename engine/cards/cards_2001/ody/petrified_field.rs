// Generated from the card store by `just card header`: notes go below the end marker.
//! Petrified Field
//! Land
//!
//! {T}: Add {C}.
//! {T}, Sacrifice this land: Return target land card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread d48ae2556e7a, rulings, ui): `just set debt` says what is left to settle.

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
