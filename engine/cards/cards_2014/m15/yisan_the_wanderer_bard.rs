// Generated from the card store by `just card header`: notes go below the end marker.
//! Yisan, the Wanderer Bard {2}{G}
//! Legendary Creature — Human Rogue Bard, 2/3
//!
//! {2}{G}, {T}, Put a verse counter on Yisan: Search your library for a creature card with mana
//! value equal to the number of verse counters on Yisan, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 33e7cd7677d6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YisanTheWandererBard
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{G}"),
        &[
            CostPart::TAP,
            CostPart::This(CostAction::PutCounters(CounterKind::Verse, 1)),
        ],
    ))
    .effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::stat(
                Stat::ManaValue,
                Comparison::Equal,
                StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Verse)),
            ),
        ]),
        Found::OntoBattlefield,
    ))])
    .card();
