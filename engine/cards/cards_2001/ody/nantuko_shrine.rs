// Generated from the card store by `just card header`: notes go below the end marker.
//! Nantuko Shrine {1}{G}{G}
//! Enchantment
//!
//! Whenever a player casts a spell, that player creates X 1/1 green Squirrel creature tokens, where
//! X is the number of cards in all graveyards with the same name as that spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static SQUIRREL: CardDef = Token::SquirrelToken.card();

const SAME_NAMED: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::EachPlayer,
    Filter::SameNameAs(&Objects::TriggeredOn),
));

pub static CARD: CardDef = Printed::NantukoShrine
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, Filter::Any))
            .where_x()
            .effect(&create_tokens_arriving(
                that_player(),
                &SQUIRREL,
                SAME_NAMED,
                Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&SQUIRREL]);
