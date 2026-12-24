// Generated from the card store by `just card header`: notes go below the end marker.
//! Awaken the Woods {X}{G}{G}
//! Sorcery
//!
//! Create X 1/1 green Forest Dryad land creature tokens. (They're affected by summoning sickness.)
// End of the generated card header.
// Provisional (unread 54affda27c62, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Awaken the Woods
static FOREST_DRYAD: CardDef = Token::ForestDryadToken.card();

pub static CARD: CardDef = Printed::AwakenTheWoods
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &FOREST_DRYAD,
        Amount::X,
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&FOREST_DRYAD]);
