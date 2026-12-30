// Generated from the card store by `just card header`: notes go below the end marker.
//! Tawnos, Urza's Apprentice {U}{R}
//! Legendary Creature — Human Artificer, 1/3
//!
//! Haste
//! {U}{R}, {T}: Copy target activated or triggered ability you control from an artifact source. You
//! may choose new targets for the copy. (Mana abilities can't be targeted.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TawnosUrzasApprentice
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Ability,
                Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Types(Types::ARTIFACT),
                ]),
            ))
            .effect(&copy_spell(target())),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
