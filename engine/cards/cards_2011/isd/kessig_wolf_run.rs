// Generated from the card store by `just card header`: notes go below the end marker.
//! Kessig Wolf Run
//! Land
//!
//! {T}: Add {C}.
//! {X}{R}{G}, {T}: Target creature gets +X/+0 and gains trample until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KessigWolfRun
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{X}{R}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::pt_by(&Amount::X, &Amount::Fixed(0), PtSigns::Plus),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
