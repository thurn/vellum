// Generated from the card store by `just card header`: notes go below the end marker.
//! Abstruse Archaic {4}
//! Creature — Avatar, 3/4
//!
//! Vigilance
//! {1}, {T}: Copy target activated or triggered ability you control from a colorless source. You
//! may choose new targets for the copy. (Mana abilities can't be targeted.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbstruseArchaic
    .keywords(Keywords::VIGILANCE)
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Ability,
                Filter::All(&[Filter::Whose(&Players::You), Filter::Colorless]),
            ))
            .effect(&copy_spell(target()))],
    )
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
