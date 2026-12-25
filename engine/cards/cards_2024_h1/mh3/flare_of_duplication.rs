// Generated from the card store by `just card header`: notes go below the end marker.
//! Flare of Duplication {1}{R}{R}
//! Instant
//!
//! You may sacrifice a nontoken red creature rather than pay this spell's mana cost.
//! Copy target instant or sorcery spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlareOfDuplication
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
        .effect(&copy_spell(target()))])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::sacrifice(Filter::All(&[
            creature(),
            nontoken(),
            Filter::Colors(Colors::RED),
        ]))],
    }])
    .card();
