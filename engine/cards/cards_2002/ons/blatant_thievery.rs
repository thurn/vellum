// Generated from the card store by `just card header`: notes go below the end marker.
//! Blatant Thievery {4}{U}{U}{U}
//! Sorcery
//!
//! For each opponent, gain control of target permanent that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlatantThievery
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Any).one_for_each_opponent())
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        ))])
    .card();
