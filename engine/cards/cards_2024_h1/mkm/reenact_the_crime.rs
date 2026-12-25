// Generated from the card store by `just card header`: notes go below the end marker.
//! Reenact the Crime {1}{U}{U}{U}
//! Instant
//!
//! Exile target nonland card in a graveyard that was put there from anywhere this turn. Copy it.
//! You may cast the copy without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReenactTheCrime
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            nonland(),
            Filter::PutIntoGraveyardThisTurn { from: None },
        ])))
        .effect(&sequence(&[
            exile(target()),
            may_cast_copy_free(Players::You, those()),
        ]))])
    .card();
