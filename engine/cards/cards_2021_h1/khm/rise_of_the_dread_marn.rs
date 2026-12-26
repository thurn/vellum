// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise of the Dread Marn {2}{B}
//! Instant
//!
//! Create X 2/2 black Zombie Berserker creature tokens, where X is the number of nontoken creatures
//! that died this turn.
//! Foretell {B} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (unread 54906d39c2dc, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rise of the Dread Marn
static ZOMBIE_BERSERKER: CardDef = Token::ZombieBerserkerToken.card();

pub static CARD: CardDef = Printed::RiseOfTheDreadMarn
    .abilities(&[
        Ability::spell().where_x().effect(&create_tokens_arriving(
            you(),
            &ZOMBIE_BERSERKER,
            Amount::Tally(
                Players::EachPlayer,
                Tally::ZoneMoves(ZoneMoves::died(&Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Token),
                ]))),
                Span::ThisTurn,
            ),
            Arrival::NONE,
        )),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{B}"))])
    .card()
    .creating(&[&ZOMBIE_BERSERKER]);
