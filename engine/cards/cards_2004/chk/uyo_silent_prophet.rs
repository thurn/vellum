// Generated from the card store by `just card header`: notes go below the end marker.
//! Uyo, Silent Prophet {4}{U}{U}
//! Legendary Creature — Moonfolk Wizard, 4/4
//!
//! Flying
//! {2}, Return two lands you control to their owner's hand: Copy target instant or sorcery spell.
//! You may choose new targets for the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UyoSilentProphet
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::Chosen(
            CostAction::ReturnToHand,
            Chosen {
                zone: Zone::Battlefield,
                filter: land(),
                other: false,
                measure: Measure::Count(2),
            },
        )],
    ))
    .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
    .effect(&copy_spell(target()))])
    .card();
