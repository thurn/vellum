// Generated from the card store by `just card header`: notes go below the end marker.
//! Drana, Kalastria Bloodchief {3}{B}{B}
//! Legendary Creature — Vampire Shaman, 4/4
//!
//! Flying
//! {X}{B}{B}: Target creature gets -0/-X until end of turn and Drana gets +X/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DranaKalastriaBloodchief
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{X}{B}{B}")))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::pt_by(
                    &Amount::Fixed(0),
                    &Amount::X,
                    PtSigns::PlusMinus,
                )],
                Duration::EndOfTurn,
            ),
            modify(
                this(),
                &[Modification::plus_pt_by(&Amount::X, &Amount::Fixed(0))],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
