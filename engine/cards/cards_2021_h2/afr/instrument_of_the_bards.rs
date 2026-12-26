// Generated from the card store by `just card header`: notes go below the end marker.
//! Instrument of the Bards {G}
//! Legendary Artifact
//!
//! At the beginning of your upkeep, you may put a harmony counter on Instrument of the Bards.
//! {3}{G}, {T}: Search your library for a creature card with mana value equal to the number of
//! harmony counters on Instrument of the Bards, reveal it, and put it into your hand. If that card
//! is legendary, create a Treasure token. Then shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::InstrumentOfTheBards
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Harmony, 1))),
        Ability::activated(Cost::of(mana("{3}{G}"), &[CostPart::TAP])).effect(&sequence(&[
            search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::Equal,
                        StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Harmony)),
                    ),
                ]),
                Found::RevealToHand,
            ),
            if_then(
                Condition::Is(those(), Filter::Supertypes(Supertypes::LEGENDARY)),
                &create_tokens(you(), &TREASURE, 1),
            ),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
