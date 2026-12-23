// Generated from the card store by `just card header`: notes go below the end marker.
//! Dubious Delicacy {2}{B}
//! Artifact — Food
//!
//! Flash
//! When this artifact enters, up to one target creature gets -3/-3 until end of turn.
//! {2}, {T}, Sacrifice this artifact: You gain 3 life.
//! {2}, {T}, Sacrifice this artifact: Target opponent loses 3 life.
// End of the generated card header.
// Provisional (oracle-gap, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DubiousDelicacy
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::opponent())
            .effect(&lose_life(target_player(), 3)),
    ])
    .card();
