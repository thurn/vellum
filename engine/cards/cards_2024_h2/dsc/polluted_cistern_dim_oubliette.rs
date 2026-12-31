// Generated from the card store by `just card header`: notes go below the end marker.
//! Polluted Cistern {1}{B}
//! Enchantment — Room
//!
//! Whenever one or more cards are put into your graveyard from your library, each opponent loses 1
//! life for each card type among those cards.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Dim Oubliette {4}{B}
//! Enchantment — Room
//!
//! When you unlock this door, mill three cards, then return a creature card from your graveyard to
//! the battlefield.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = room(&doors(
    Card::PollutedCisternDimOubliette,
    &halves(
        Printed::PollutedCistern.abilities(&[Ability::triggered(
            &Trigger::put_into_graveyard_from(ZoneSet::LIBRARY, Subject::A(Filter::Any))
                .whose(Players::You)
                .batched(),
        )
        .effect(&Effect::LoseLife {
            player: each_opponent(),
            amount: Amount::CardTypesAmong(&Objects::TriggeredOn),
        })]),
        Printed::DimOubliette.abilities(&[when_unlocked(&sequence(&[
            mill(you(), 3),
            choose(
                you(),
                cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ]))]),
    ),
));

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
Scenario::new(
        "Polluted Cistern doesn't count the Ornithopters Unseal the Necropolis mills from an opponent",
    )
    .interaction(&[Card::UnsealTheNecropolis])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
        ],
    )
    .hand(
        P0,
        &[Card::PollutedCisternDimOubliette, Card::UnsealTheNecropolis],
    )
    .library(P0, &[Card::Forest, Card::Forest, Card::Forest])
    .library(
        P1,
        &[Card::Ornithopter, Card::Ornithopter, Card::Ornithopter],
    )
    .actions(&[
        Action::cast(P0, Card::PollutedCisternDimOubliette),
        Action::pass(P0),
        Action::cast(P0, Card::UnsealTheNecropolis),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(Card::Ornithopter),
            count: 3,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 19,
        }),
    ]),
    ];
}
