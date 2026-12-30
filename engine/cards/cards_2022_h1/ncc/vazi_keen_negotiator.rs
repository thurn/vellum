// Generated from the card store by `just card header`: notes go below the end marker.
//! Vazi, Keen Negotiator {2}{B}{R}{G}
//! Legendary Creature — Human Advisor, 3/3
//!
//! Haste
//! {T}: Target opponent creates X Treasure tokens, where X is the number of Treasure tokens you
//! created this turn.
//! Whenever an opponent casts a spell or activates an ability, if mana from a Treasure was spent to
//! cast it or activate it, put a +1/+1 counter on target creature, then draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::VaziKeenNegotiator
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::opponent())
            .where_x()
            .effect(&create_tokens_arriving(
                target_player(),
                &TREASURE,
                Amount::Tally(
                    Players::You,
                    Tally::CreatedMatching(&Filter::Subtype(Subtype::Treasure)),
                    Span::ThisTurn,
                ),
                Arrival::NONE,
            )),
        Ability::triggered(
            &const { Trigger::pays_with_mana_from(Players::EachOpponent, Subtype::Treasure) },
        )
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            draw(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card()
    .creating(&[&TREASURE]);
