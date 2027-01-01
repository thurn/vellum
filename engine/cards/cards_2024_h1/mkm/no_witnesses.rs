// Generated from the card store by `just card header`: notes go below the end marker.
//! No Witnesses {2}{W}{W}
//! Sorcery
//!
//! Each player who controls the most creatures investigates. Then destroy all creatures. (To
//! investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

/// The creatures that "you" control, read with each player as "you".
const YOUR_CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[
    creature(),
    Filter::Whose(&Players::You),
])));

/// "Each player who controls the most creatures": they investigate together.
const WHO_CONTROL_THE_MOST_CREATURES: Players = Players::Who(
    &Players::EachPlayer,
    &Condition::Compare(
        YOUR_CREATURES,
        Comparison::AtLeast,
        Amount::Most(Players::EachPlayer, &YOUR_CREATURES),
    ),
);

static THEY_INVESTIGATE: KeywordEffect = KeywordEffect::Investigate {
    player: WHO_CONTROL_THE_MOST_CREATURES,
    count: 1,
    token: &CLUE,
};

pub static CARD: CardDef = Printed::NoWitnesses
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Keyword(&THEY_INVESTIGATE),
        destroy(permanents(creature())),
    ]))])
    .card()
    .creating(&[&CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PLAINS: &[&str] = &[Card::Plains, Card::Plains, Card::Plains, Card::Plains];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("No Witnesses: only the player with the most creatures investigates")
            .at(3, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::Vanilla,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::NoWitnesses])
            .actions(&[
                ME.casts(Card::NoWitnesses),
                Resolve,
                ME.controls("Clue Token", 1),
                THEM.controls("Clue Token", 0),
                ME.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::Vanilla, 0),
            ]),
        Scenario::new("No Witnesses: players tied for the most creatures each investigate")
            .at(3, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::NoWitnesses])
            .actions(&[
                ME.casts(Card::NoWitnesses),
                Resolve,
                ME.controls("Clue Token", 1),
                THEM.controls("Clue Token", 1),
            ]),
        Scenario::new("No Witnesses: with no creatures, each player investigates")
            .at(3, P0, TurnStep::PrecombatMain)
            .battlefield(P0, PLAINS)
            .hand(P0, &[Card::NoWitnesses])
            .actions(&[
                ME.casts(Card::NoWitnesses),
                Resolve,
                ME.controls("Clue Token", 1),
                THEM.controls("Clue Token", 1),
            ]),
    ];
}
