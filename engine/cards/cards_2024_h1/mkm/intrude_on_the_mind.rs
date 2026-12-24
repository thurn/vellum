// Generated from the card store by `just card header`: notes go below the end marker.
//! Intrude on the Mind {3}{U}{U}
//! Instant
//!
//! Reveal the top five cards of your library and separate them into two piles. An opponent chooses
//! one of those piles. Put that pile into your hand and the other into your graveyard. Create a 0/0
//! colorless Thopter artifact creature token with flying, then put a +1/+1 counter on it for each
//! card put into your graveyard this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THOPTER: CardDef = Token::ThopterTokenC00.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::IntrudeOnTheMind
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(5),
            take: Taken::RevealedPiles {
                chooser: &Players::EachOpponent,
            },
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        },
        Effect::CreateTokensWithCounters(&CounteredTokens {
            player: you(),
            token: &THOPTER,
            count: Amount::Fixed(1),
            kind: CounterKind::PlusOne,
            counters: Amount::ThatMany,
        }),
    ]))])
    .card()
    .creating(&[&THOPTER]);
