// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderscape Apprentice {R}
//! Creature — Human Wizard, 1/1
//!
//! {B}, {T}: Target player loses 1 life.
//! {G}, {T}: Target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 001ff4482e8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderscapeApprentice
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&lose_life(target_player(), 1)),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
