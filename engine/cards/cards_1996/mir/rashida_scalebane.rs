// Generated from the card store by `just card header`: notes go below the end marker.
//! Rashida Scalebane {3}{W}{W}
//! Legendary Creature — Human Soldier, 3/4
//!
//! {T}: Destroy target attacking or blocking Dragon. It can't be regenerated. You gain life equal
//! to its power.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::RashidaScalebane
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Dragon),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::Power(Objects::Target(SpecIx::new(0))),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
