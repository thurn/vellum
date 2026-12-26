// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani, Sleeper Agent {1}{G}{G/W/P}{W}
//! Legendary Planeswalker — Ajani, loyalty 4
//!
//! Compleated ({G/W/P} can be paid with {G}, {W}, or 2 life. If life was paid, this planeswalker
//! enters with two fewer loyalty counters.)
//! +1: Reveal the top card of your library. If it's a creature or planeswalker card, put it into
//! your hand. Otherwise, you may put it on the bottom of your library.
//! −3: Distribute three +1/+1 counters among up to three target creatures. They gain vigilance
//! until end of turn.
//! −6: You get an emblem with "Whenever you cast a creature or planeswalker spell, target opponent
//! gets two poison counters."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_PLANESWALKER: Filter = Filter::AnyOf(&[
    Filter::Types(Types::CREATURE),
    Filter::Types(Types::PLANESWALKER),
]);

pub static EMBLEM: CardDef = card(
    "Ajani, Sleeper Agent Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        CREATURE_OR_PLANESWALKER,
    ))
    .target(&TargetSpec::opponent())
    .effect(&add_player_counters(
        target_player(),
        CounterKind::Poison,
        2,
    ))])],
);

pub static CARD: CardDef = Printed::AjaniSleeperAgent
    .abilities(&[
        Ability::compleated(),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            reveal(top_of_library(&Players::You, 1)),
            if_else(
                Condition::Is(those(), CREATURE_OR_PLANESWALKER),
                &return_to_hand(those()),
                &may(you(), &put_into_library(those(), LibraryPosition::Bottom)),
            ),
        ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature().range(0, 3))
            .effect(&sequence(&[
                distribute_counters(CounterKind::PlusOne, 3),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::VIGILANCE)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::activated(Cost::loyalty(-6)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AJANI: &str = Card::AjaniSleeperAgent;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("−3 with no creatures to choose still pays its loyalty")
                .permanents(
                    P0,
                    &[Permanent::new(AJANI).counters(CounterKind::Loyalty, 4)],
                )
                .actions(&[
                    ME.activates(AJANI, 2),
                    Resolve,
                    ME.counters(AJANI, CounterKind::Loyalty, 1),
                ]),
        ];
}
