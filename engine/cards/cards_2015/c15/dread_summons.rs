// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Summons {X}{B}{B}
//! Sorcery
//!
//! Each player mills X cards. For each creature card put into a graveyard this way, you create a
//! tapped 2/2 black Zombie creature token. (To mill a card, a player puts the top card of their
//! library into their graveyard.)
// End of the generated card header.

use crate::prelude::*;

static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::DreadSummons
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Mill {
            player: each_player(),
            count: Amount::X,
        },
        Effect::CreateTokens {
            player: Players::You,
            token: &ZOMBIE,
            count: Amount::Count(&Objects::Matching(
                &Objects::Those,
                Filter::Types(Types::CREATURE),
            )),
            arrival: Arrival::TAPPED,
        },
    ]))])
    .card()
    .creating(&[&ZOMBIE]);
