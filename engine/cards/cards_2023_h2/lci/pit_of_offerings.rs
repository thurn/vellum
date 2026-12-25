// Generated from the card store by `just card header`: notes go below the end marker.
//! Pit of Offerings
//! Land — Cave
//!
//! This land enters tapped.
//! When this land enters, exile up to three target cards from graveyards.
//! {T}: Add {C}.
//! {T}: Add one mana of any of the exiled cards' colors.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PitOfOfferings
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to(
                3,
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&exile_linked(target())),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(Cost::TAP, &[Term::colors_of_exiled_with_this()]),
    ])
    .card();
