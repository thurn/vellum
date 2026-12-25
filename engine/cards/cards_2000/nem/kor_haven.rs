// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Haven
//! Legendary Land
//!
//! {T}: Add {C}.
//! {1}{W}, {T}: Prevent all combat damage that would be dealt by target attacking creature this
//! turn.
// End of the generated card header.
// Provisional (unread d2d072744696, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorHaven
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&prevent_damage(
                Recipients::Permanents(target()),
                Prevention::All,
                None,
                PreventSide::By,
                true,
            )),
    ])
    .card();
