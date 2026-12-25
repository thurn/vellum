// Generated from the card store by `just card header`: notes go below the end marker.
//! Nantuko Mentor {2}{G}
//! Creature — Insect Druid, 1/1
//!
//! {2}{G}, {T}: Target creature gets +X/+X until end of turn, where X is that creature's power.
// End of the generated card header.
// Provisional (unread 9f4e3781777e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::NantukoMentor
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::TAP]))
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Power(Objects::Target(SpecIx::new(0))),
                    &Amount::Power(Objects::Target(SpecIx::new(0))),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
