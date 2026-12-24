// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirrorpool
//! Land
//!
//! This land enters tapped.
//! {T}: Add {C}.
//! {2}{C}, {T}, Sacrifice this land: Copy target instant or sorcery spell you control. You may
//! choose new targets for the copy.
//! {4}{C}, {T}, Sacrifice this land: Create a token that's a copy of target creature you control.
// End of the generated card header.
// Provisional (unread c07283997ef9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mirrorpool
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{2}{C}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]),
        ))
        .effect(&copy_spell(target())),
        Ability::activated(Cost::of(
            mana("{4}{C}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&create_copy(you(), target())),
    ])
    .card();
