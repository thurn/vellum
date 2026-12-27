// Generated from the card store by `just card header`: notes go below the end marker.
//! Helvault {3}
//! Legendary Artifact
//!
//! {1}, {T}: Exile target creature you control.
//! {7}, {T}: Exile target creature you don't control.
//! When Helvault is put into a graveyard from the battlefield, return all cards exiled with it to
//! the battlefield under their owners' control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Helvault
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), yours()]),
            ))
            .effect(&exile_linked(target())),
        Ability::activated(Cost::of(mana("{7}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Not(&yours())]),
            ))
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::DIES).effect(&return_to_battlefield(Objects::ExiledWithThis)),
    ])
    .card();
