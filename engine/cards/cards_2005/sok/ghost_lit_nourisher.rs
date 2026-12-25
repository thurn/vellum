// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost-Lit Nourisher {2}{G}
//! Creature — Spirit, 2/1
//!
//! {2}{G}, {T}: Target creature gets +2/+2 until end of turn.
//! Channel — {3}{G}, Discard this card: Target creature gets +4/+4 until end of turn.
// End of the generated card header.
// Provisional (unread fbec8a712442, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostLitNourisher
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::channel(mana("{3}{G}"))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(4, 4)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
