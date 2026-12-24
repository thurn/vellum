// Generated from the card store by `just card header`: notes go below the end marker.
//! Riptide Laboratory
//! Land
//!
//! {T}: Add {C}.
//! {1}{U}, {T}: Return target Wizard you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 72ca0026af01, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiptideLaboratory
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Wizard),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
