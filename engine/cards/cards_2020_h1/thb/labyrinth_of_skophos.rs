// Generated from the card store by `just card header`: notes go below the end marker.
//! Labyrinth of Skophos
//! Land
//!
//! {T}: Add {C}.
//! {4}, {T}: Remove target attacking or blocking creature from combat.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

pub static CARD: CardDef = Printed::LabyrinthOfSkophos
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&Effect::Keyword(&KeywordEffect::RemoveFromCombat(target()))),
    ])
    .card();
