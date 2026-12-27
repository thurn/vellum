// Generated from the card store by `just card header`: notes go below the end marker.
//! Drowner of Hope {5}{U}
//! Creature — Eldrazi, 5/5
//!
//! Devoid (This card has no color.)
//! When this creature enters, create two 1/1 colorless Eldrazi Scion creature tokens. They have
//! "Sacrifice this token: Add {C}."
//! Sacrifice an Eldrazi Scion: Tap target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::DrownerOfHope
    .keywords(Keywords::DEVOID)
    .abilities(&[
        when_enters(&create_tokens(you(), &ELDRAZI_SCION, 2)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::All(&[
            Filter::Subtype(Subtype::Scion),
            Filter::Subtype(Subtype::Eldrazi),
        ]))]))
        .target(&TargetSpec::creature())
        .effect(&Effect::Tap(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&ELDRAZI_SCION]);
