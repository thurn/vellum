// Generated from the card store by `just card header`: notes go below the end marker.
//! Hour of Promise {4}{G}
//! Sorcery
//!
//! Search your library for up to two land cards, put them onto the battlefield tapped, then
//! shuffle. Then if you control three or more Deserts, create two 2/2 black Zombie creature tokens.
// End of the generated card header.
// Provisional (unread 7eab54032cbf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hour of Promise
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::HourOfPromise
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Search {
            player: Players::You,
            filter: Filter::Types(Types::LAND),
            count: Amount::Fixed(2),
            found: Found::OntoBattlefieldTapped,
        },
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Desert),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ),
            &create_tokens(you(), &ZOMBIE, 2),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card()
    .creating(&[&ZOMBIE]);
