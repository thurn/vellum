// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivien, Monsters' Advocate {3}{G}{G}
//! Legendary Planeswalker — Vivien, loyalty 3
//!
//! You may look at the top card of your library any time.
//! You may cast creature spells from the top of your library.
//! +1: Create a 3/3 green Beast creature token. Put your choice of a reach counter, a vigilance
//! counter, or a trample counter on it.
//! −2: When you next cast a creature spell this turn, search your library for a creature card with
//! lesser mana value, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEAST: CardDef = Token::BeastToken.card();

const LESSER: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::stat(
        Stat::ManaValue,
        Comparison::LessThan,
        StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
    ),
]);

pub static CARD: CardDef = Printed::VivienMonstersAdvocate
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: creature(),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            create_tokens(you(), &BEAST, 1),
            add_counter_of_choice(
                those(),
                &[
                    CounterKind::Reach,
                    CounterKind::Vigilance,
                    CounterKind::Trample,
                ],
            ),
        ])),
        Ability::activated(Cost::loyalty(-2)).effect(&delay(4)),
        Ability::triggered(&Trigger::casts(Players::You, creature()).next_this_turn())
            .effect(&search(you(), LESSER, Found::OntoBattlefield)),
    ])
    .card()
    .creating(&[&BEAST]);
