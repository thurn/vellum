// Generated from the card store by `just card header`: notes go below the end marker.
//! Prying Questions {2}{B}
//! Sorcery
//!
//! Target opponent loses 3 life and puts a card from their hand on top of their library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PryingQuestions
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 3),
            put_back(target_player(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
