// Generated from the card store by `just card header`: notes go below the end marker.
//! Occult Epiphany {X}{U}
//! Instant
//!
//! Draw X cards, then discard X cards. Create a 1/1 white Spirit creature token with flying for
//! each card type among cards discarded this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::OccultEpiphany
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::X,
        },
        Effect::Discard {
            player: you(),
            count: Amount::X,
        },
        create_tokens_arriving(
            you(),
            &SPIRIT,
            Amount::CardTypesAmong(&Objects::Those),
            Arrival::NONE,
        ),
    ]))])
    .card()
    .creating(&[&SPIRIT]);
