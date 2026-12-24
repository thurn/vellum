// Generated from the card store by `just card header`: notes go below the end marker.
//! Erratic Portal {4}
//! Artifact
//!
//! {1}, {T}: Return target creature to its owner's hand unless its controller pays {1}.
// End of the generated card header.
// Provisional (unread 42ffddb8ec85, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErraticPortal
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&unless_pays(
                &return_to_hand(target()),
                its_controller(),
                mana("{1}"),
            ))],
    )
    .card();
