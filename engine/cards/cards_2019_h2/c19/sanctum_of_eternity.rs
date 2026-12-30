// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum of Eternity
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Return target commander you own from the battlefield to your hand. Activate only
//! during your turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanctumOfEternity
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .during_your_turn()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Commander,
                Filter::Owned(&Players::You),
            ])))
            .effect(&return_to_hand(target())),
    ])
    .card();
