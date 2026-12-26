// Generated from the card store by `just card header`: notes go below the end marker.
//! Angrath's Rampage {B}{R}
//! Sorcery
//!
//! Choose one —
//! • Target player sacrifices an artifact of their choice.
//! • Target player sacrifices a creature of their choice.
//! • Target player sacrifices a planeswalker of their choice.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngrathsRampage
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sacrifice_chosen(target_player(), Filter::Types(Types::ARTIFACT), 1),
            &[TargetSpec::player()],
        ),
        Mode::new(
            &sacrifice_chosen(target_player(), creature(), 1),
            &[TargetSpec::player()],
        ),
        Mode::new(
            &sacrifice_chosen(target_player(), Filter::Types(Types::PLANESWALKER), 1),
            &[TargetSpec::player()],
        ),
    ]))])
    .card();
