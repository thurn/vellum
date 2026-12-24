// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Mayhem {2}{R}{W}
//! Sorcery
//!
//! Create three 1/1 red Gremlin creature tokens. Gremlins you control gain menace, lifelink, and
//! haste until end of turn. (A creature with menace can't be blocked except by two or more
//! creatures.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Midnight Mayhem
static GREMLIN: CardDef = Token::GremlinToken.card();

pub static CARD: CardDef = Printed::MidnightMayhem
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &GREMLIN, 3),
        modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Gremlin),
            ])),
            &[Modification::AddKeywords(
                Keywords::MENACE
                    .union(Keywords::LIFELINK)
                    .union(Keywords::HASTE),
            )],
            Duration::EndOfTurn,
        ),
    ]))])
    .card()
    .creating(&[&GREMLIN]);
