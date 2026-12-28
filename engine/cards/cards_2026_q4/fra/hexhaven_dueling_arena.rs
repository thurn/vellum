// Generated from the card store by `just card header`: notes go below the end marker.
//! Hexhaven Dueling Arena
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}: Target creature that attacked this turn becomes prepared. Activate only as a sorcery.
//! (Only creatures with prepare spells can become prepared.)
//! {4}, {T}: Target creature becomes prepared.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HexhavenDuelingArena
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::AttackedThisTurn,
            ])))
            .effect(&Effect::SetPrepared {
                objects: target(),
                prepared: true,
            }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::SetPrepared {
                objects: target(),
                prepared: true,
            }),
    ])
    .card();
