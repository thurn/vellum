// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Chant {2}{W}
//! Instant
//!
//! All damage that would be dealt this turn to target creature you control by a source of your
//! choice is dealt to another target creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorChant
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[creature(), yours()])),
            TargetSpec::creature().distinct(),
        ])
        .effect(&redirect_all_from_chosen_source(
            Objects::Target(vellum_card::SpecIx::new(0)),
            Objects::Target(vellum_card::SpecIx::new(1)),
        ))])
    .card();
