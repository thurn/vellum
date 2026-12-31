// Generated from the card store by `just card header`: notes go below the end marker.
//! Walking Sponge {1}{U}
//! Creature — Sponge, 1/1
//!
//! {T}: Target creature loses your choice of flying, first strike, or trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WalkingSponge
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&one_of(&[
            modify(
                target(),
                &[Modification::LoseKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
            modify(
                target(),
                &[Modification::LoseKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            ),
            modify(
                target(),
                &[Modification::LoseKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
