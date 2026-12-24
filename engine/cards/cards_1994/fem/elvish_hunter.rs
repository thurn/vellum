// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Hunter {1}{G}
//! Creature — Elf Archer, 1/1
//!
//! {1}{G}, {T}: Target creature doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (unread b9c9aba9906d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishHunter
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&skip_next_untap(target())),
    ])
    .card();
