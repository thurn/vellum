// Generated from the card store by `just card header`: notes go below the end marker.
//! Amzu, Swarm's Hunger {3}{B}{G}
//! Legendary Creature — Insect Shaman, 3/3
//!
//! Flying, menace
//! Other Insects you control have menace.
//! Whenever one or more cards leave your graveyard, you may create a 1/1 black and green Insect
//! creature token, then put a number of +1/+1 counters on it equal to the greatest mana value among
//! those cards. Do this only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::AmzuSwarmsHunger
    .keywords(Keywords::FLYING.union(Keywords::MENACE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Insect),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::triggered(
            &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
        )
        .effect(&may(
            you(),
            &Effect::CreateTokensWithCounters(&CounteredTokens {
                player: you(),
                token: &INSECT,
                count: Amount::Fixed(1),
                kind: CounterKind::PlusOne,
                counters: Amount::GreatestMovedManaValue,
            }),
        ))
        .do_only_once_each_turn(),
    ])
    .card()
    .creating(&[&INSECT]);
