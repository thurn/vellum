// Generated from the card store by `just card header`: notes go below the end marker.
//! Hierophant's Chalice {3}
//! Artifact
//!
//! When this artifact enters, target opponent loses 1 life and you gain 1 life.
//! {T}: Add {C}.
// End of the generated card header.
// Phase draft 37916f35aad0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
