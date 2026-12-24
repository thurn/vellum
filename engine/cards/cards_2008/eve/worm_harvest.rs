// Generated from the card store by `just card header`: notes go below the end marker.
//! Worm Harvest {2}{B/G}{B/G}{B/G}
//! Sorcery
//!
//! Create a 1/1 black and green Worm creature token for each land card in your graveyard.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Provisional (unread e15cd411b9c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Worm Harvest
static WORM: CardDef = Token::WormToken.card();

pub static CARD: CardDef = Printed::WormHarvest
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &WORM,
        Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::LAND),
        )),
        Arrival::NONE,
    ))])
    .casting(&[CastingOption::Retrace])
    .card()
    .creating(&[&WORM]);
