// Generated from the card store by `just card header`: notes go below the end marker.
//! Dino DNA {1}
//! Artifact
//!
//! Imprint — {1}, {T}: Exile target creature card from a graveyard. Activate only as a sorcery.
//! {6}: Create a token that's a copy of target creature card exiled with this artifact, except it's
//! a 6/6 green Dinosaur creature with trample. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::ColorWords;

pub static CARD: CardDef = Printed::DinoDna
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .imprint()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&exile_linked(target())),
        Ability::activated(Cost::mana(mana("{6}")))
            .as_a_sorcery()
            .target(&TargetSpec::exiled_with_this(Filter::Types(
                Types::CREATURE,
            )))
            .effect(&create_copy_except(you(), target(), ExceptIx::new(0))),
    ])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(6, 6),
        CopyChange::Colors(ColorWords::new(Colors::GREEN)),
        CopyChange::SetCardTypes(Types::CREATURE),
        CopyChange::CreatureType(Subtype::Dinosaur),
        CopyChange::AddKeywords(Keywords::TRAMPLE),
    ])])
    .card();
