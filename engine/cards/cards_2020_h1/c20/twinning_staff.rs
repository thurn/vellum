// Generated from the card store by `just card header`: notes go below the end marker.
//! Twinning Staff {3}
//! Artifact
//!
//! If you would copy a spell one or more times, instead copy it that many times plus an additional
//! time. You may choose new targets for the additional copy.
//! {7}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the
//! copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwinningStaff
    .abilities(&[
        Ability::replacing(&Replacement::copies_spell_again(Players::You)),
        Ability::activated(Cost::of(mana("{7}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[instant_or_sorcery(), yours()]),
            ))
            .effect(&copy_spell(target())),
    ])
    .card();
