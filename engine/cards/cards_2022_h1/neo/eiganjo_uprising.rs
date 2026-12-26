// Generated from the card store by `just card header`: notes go below the end marker.
//! Eiganjo Uprising {X}{R}{W}
//! Sorcery
//!
//! Create X 2/2 white Samurai creature tokens with vigilance. They gain menace and haste until end
//! of turn.
//! Each opponent creates X minus one 2/2 white Samurai creature tokens with vigilance.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SAMURAI: CardDef = Token::SamuraiToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::EiganjoUprising
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens_arriving(you(), &SAMURAI, Amount::X, Arrival::NONE),
        modify(
            those(),
            &[Modification::AddKeywords(
                Keywords::MENACE.union(Keywords::HASTE),
            )],
            Duration::EndOfTurn,
        ),
        create_tokens_arriving(
            Players::EachOpponent,
            &SAMURAI,
            Amount::Difference(&Amount::X, &Amount::Fixed(1)),
            Arrival::NONE,
        ),
    ]))])
    .card()
    .creating(&[&SAMURAI]);
