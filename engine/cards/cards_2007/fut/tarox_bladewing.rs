// Generated from the card store by `just card header`: notes go below the end marker.
//! Tarox Bladewing {2}{R}{R}{R}
//! Legendary Creature — Dragon, 4/3
//!
//! Flying, haste
//! Grandeur — Discard another card named Tarox Bladewing: Tarox Bladewing gets +X/+X until end of
//! turn, where X is its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const POWER: Amount = Amount::Power(Objects::This);

pub static CARD: CardDef = Printed::TaroxBladewing
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Named(
            "Tarox Bladewing",
        ))]))
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(&POWER, &POWER)],
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Grandeur")])
    .card();
