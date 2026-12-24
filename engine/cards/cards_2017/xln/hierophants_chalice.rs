// Generated from the card store by `just card header`: notes go below the end marker.
//! Hierophant's Chalice {3}
//! Artifact
//!
//! When this artifact enters, target opponent loses 1 life and you gain 1 life.
//! {T}: Add {C}.
// End of the generated card header.
// Provisional (unread 37916f35aad0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HierophantsChalice
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(target_player(), 1),
                gain_life(you(), 1),
            ])),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();
