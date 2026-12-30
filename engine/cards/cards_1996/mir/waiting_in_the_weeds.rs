// Generated from the card store by `just card header`: notes go below the end marker.
//! Waiting in the Weeds {1}{G}{G}
//! Sorcery
//!
//! Each player creates a 1/1 green Cat creature token for each untapped Forest they control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rin and Seri, Inseparable

static CAT: CardDef = Token::CatToken.card();

/// "Each untapped Forest they control."
static UNTAPPED_FORESTS: Objects = permanents_controlled_by(
    &Players::ThatPlayer,
    Filter::All(&[Filter::Subtype(Subtype::Forest), untapped()]),
);

pub static CARD: CardDef = Printed::WaitingInTheWeeds
    .abilities(&[Ability::spell().effect(&for_each_player(
        each_player(),
        &create_tokens_arriving(
            that_player(),
            &CAT,
            Amount::Count(&UNTAPPED_FORESTS),
            Arrival::NONE,
        ),
    ))])
    .card()
    .creating(&[&CAT]);
