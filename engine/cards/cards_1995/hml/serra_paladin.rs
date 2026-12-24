// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra Paladin {2}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! {T}: Prevent the next 1 damage that would be dealt to any target this turn.
//! {1}{W}{W}, {T}: Target creature gains vigilance until end of turn.
// End of the generated card header.
// Provisional (unread 3c82579e734d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SerraPaladin
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1)),
        Ability::activated(Cost::of(mana("{1}{W}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
